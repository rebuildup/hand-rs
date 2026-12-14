# 手のデータを描画環境へ渡す

Issue #8。基準は release-0-9-0 の 0757089。解剖モデル、指令、接触計算、既存WASMの関数名とメモリ配置は変更しない。

- Rustの呼び出し側が時刻または手の姿勢を決める。GPU、ウィンドウ、ブラウザ、描画スレッドを要求しない。左右と各手の指関節、変形後の頂点・法線、原型上の座標、三角形の向きを明示する。計算した荷重と演技上の指令は別に渡す。
- ネイティブのホストは任意機能のC ABIで利用する。ハンドルごとに状態を分離し、寿命、エラー時の扱い、破棄をテストする。
- シェーダーでの実描画と、描画APIを使わない出力を同じデータから生成する。既存の打鍵と追加6演技、ペン、握りは補正済みの点群を比較する。異なる時刻順、左右の面、独立した利用プロジェクト、WASMの互換性を検証する。

## 入口を選ぶ

| 使いたいもの | 呼び出し | 出力 |
| --- | --- | --- |
| 自分の指令による運動 | `State::step` または `advance` → `Skeleton::new` | 既存の骨格と腱の状態 |
| 指先の軌跡、線画、パーティクルの発生位置 | `render::joints(&rig, side)` | 表面を生成せず5指×4点 |
| 任意の骨格の皮膚 | `model.pose(&rig, side)` | 片手の `HandMesh` |
| 既存の動き | `model.sample(clip, seconds)?` | 接触補正を含む `Frame` |
| 摩擦などを変えたペンの順動力学 | `model.from_live(performance.get(tick))` | 補正済みの右手とペンの状態 |

```rust
use hand_motion::{Body, Drive, Skeleton, State, render::{joints, Detail, Model, Side}};
let model = Model::new(Detail::Preview);
let body = Body::default();
let mut state = State::default();
state.advance(body, 1200, |_| Drive {
    opposition: 0.52, curl: [0.2, 0.6, 0.3, 0.4, 0.5], ..Drive::default()
});
let rig = Skeleton::new(body, &state);
let tracks = joints(&rig, Side::Right);
let mesh = model.pose(&rig, Side::Right);
assert_eq!(tracks, mesh.joints);
```

`advance` の第2引数は累積ステップ数。1200 は0.5秒。巻き戻しには以前の `State` を復元する。既存の動きは `sample` に秒を指定して順不同で取得できる。戻り値は呼び出し側が所有し、次のサンプル後も有効。モデルは初期化コストがあるので使い回す。ペンのシミュレーションは初回に計算して保持する。毎回のメッシュ生成はCPU上で行い、頂点用のメモリを確保する。リアルタイムのフレームレートは保証しない。

## 時間と座標

`0..=clip.duration()` の範囲外と非有限値はエラー。ループや停止はホスト側で処理する。Study と ThumbAround は直近の1/2400秒に丸める。シワ量は `model.set_wrinkles(1.0)?`、範囲は0〜1.5。Cの列挙順は `Clip::ALL` と共通。既存のWASM内部モード番号とは独立。

| 番号 | Clip | 秒 | 付随データ |
| --- | --- | --- | --- |
| 0 | Study | 6 | 前腕と指 |
| 1, 2 | Grip, Opposition | 各5 | 握り、母指対立 |
| 3 | ThumbAround | 1.88 | ペンの棒、軸中央、指腹3点の接触、5指の補助接触 |
| 4 | Typing | 5 | 両手、キー配列と深さ、打鍵、入力数、荷重 N |
| 5〜10 | Writing, Phone, Piano, Pads, Mixer, Wave | 各4 | 5指の演技値、道具の三角形列。Waveは道具なし |

`Interaction::Pen` は `patches[i].hit.pressure` が Pa、`patches[i].load()` が N。キーボードの力もモデルの推定値。`Interaction::Study` の `activation` は演技の制御値。実際の圧力として扱わない。道具は3頂点で1面。各頂点の先頭3成分が位置、4成分目は RGB24 整数を f32 の数値で格納する。接触のないモードでは `Interaction::None`。旧ヒューリスティック版のペン回しは従来の `trick` から利用する。

右手の基準姿勢は +X が親指側、+Y が指先、+Z が手のひら。姿勢指定で左手を選ぶと X 軸方向を反転する。机上の動きは +Z が上で、各手をすでにワールド座標に配置している。Typing は +Y が打鍵者から遠ざかる方向。各指は親指から小指の順で、関節中心を根元から3つと指腹中心を返す。接触による皮膚の変形は指腹中心の座標には含めない。

## 頂点とシェーダー

`Detail` は Preview 16,890、Studio 67,554、High 270,210 頂点／手。標準は Studio。頂点は同じ詳細度の中で対応が固定される。インデックスは手ごとに0から始まる u32 の三角形リスト。外側から見て反時計回りで、左の巻き順は補正済み。同じモデルと左右ならインデックスを一度だけ転送し、次から頂点だけ更新する。法線は変形後の三角形から面積で重み付けして計算する。

| location | バイト位置 | 形式 | 内容 |
| --- | ---: | --- | --- |
| 0 | 0 | Float32x3 | 変形後の XYZ、mm |
| 1 | 12 | Float32x3 | 法線 |
| 2 | 24 | Float32x4 | 右手原型の XYZ、mm と掌側の重み 0〜1 |

ストライドは40バイト。`vertex_bytes()` と `index_bytes()` はホストのバイト順で借用する。WGSLの頂点入力レイアウトを使う。ストレージバッファ内の vec3 配列はアラインメントが異なる。左手でも原型座標は同じなので、模様は皮膚の変形に追従する。

- `render::shaders::{GLSL_VERTEX, GLSL_FRAGMENT}` は OpenGL 3.3。style は0が立体、1が等高線、2は点描画。投影行列と法線行列はホストから渡す。
- `render::shaders::WGSL` は WebGPU の `vs_main` と `fs_main`。group 0 binding 0 に列優先の mat4x4f 2個、合計128バイトを渡す。順にクリップ空間への変換、法線の変換。非一様スケールでは法線に逆転置を使う。[実行例](../tools/check_webgpu.py)。
- 頂点を加工して再利用する場合も骨格や物理の再計算は不要。シェーダーで追加変形してもRust側の接触計算には戻らない。

## C、Python、映像制作

```sh
cargo build --release --locked --offline --features native
cc -std=c11 -Iinclude examples/native.c -Ltarget/release -lhand_motion -Wl,-rpath,"$PWD/target/release" -o target/native
target/native
cargo run --release --locked --offline --example paths > paths.svg
python tools/export_glb.py typing typing.glb --start 0.57 --detail 2
python tools/export_glb.py wave wave.glb --end 4 --fps 12
python tools/showcase.py styles.png
python tools/showcase.py styles.mp4
```

上のリンク例は Linux 用。共有ライブラリは各ターゲットでビルドする。ABI 1 の型は [hand_motion.h](../include/hand_motion.h) を参照。`hm_create` 後に `hm_sample` または `hm_pose` を呼び、`hm_hand` で左右別に取得する。任意姿勢の角度はラジアンで、親指は CMC/MCP/IP、残りは MCP/PIP/DIP。指定角の解剖学的な妥当性は呼び出し側で管理する。失敗時は0を返し、直前のフレームを保持する。借用ポインタの有効期限は次の更新成功または `hm_destroy` まで。1ハンドルを複数スレッドで同時に扱わない。C ABI は手の形状と関節に限定し、演技別の付随データはRustで扱う。

Python の窓口は標準ライブラリのみ。読み出したバイト列はコピーなので次の更新後も有効。

```python
# tools/ を Python の検索パスに入れる
from hand_native import Model, Pose
with Model(detail=1) as model:
    pose = Pose()
    pose.angles[1][1] = 0.7
    left = model.pose('left', pose)
    pair = model.sample('typing', 0.57)
```

GLB 出力には NumPy を使う。メートル単位に変換し、机上ではノードの回転で +Z を glTF の +Y に合わせる。出力は手の表面で、道具・ボーンリグ・接触値・シェーダーを含まない。アニメーションは各時刻の位置と法線をモーフターゲットで線形補間する。長尺や高密度ではファイルが大きくなるため、区間を分けるかホストで逐次サンプルする。1回の出力は240ターゲットまで。GLSL例は ModernGL、EGL、NumPy、Pillow、動画のみ FFmpeg が必要。

[検証記録](../results/rendering.md)
