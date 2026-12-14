# hand-rs

肘付近から指先までを扱う Rust ライブラリ `hand-motion`。0.10.0 開発版。自分で指定した姿勢や11種類の動きから、指の関節、皮膚の頂点、法線、三角形を取得できる。時刻、描画、カメラ、出力形式は呼び出し側で決める。

## 組み込む

```toml
[dependencies]
hand-motion = { git = "https://github.com/rebuildup/hand-rs", branch = "release-0-10-0" }
```

```rust
use hand_motion::render::{Clip, Model, Side};

let model = Model::default(); // 初期化は一度
let frame = model.sample(Clip::Typing, 0.57).unwrap();
let hand = frame.hand(Side::Left).unwrap();
let tip_mm = hand.joints[1][3]; // 人差し指の指腹中心
let vertices = hand.vertex_bytes();
let indices = hand.index_bytes();
```

- [Rust APIとデータの仕様](docs/rendering.md) · [自作の指令から指先の軌跡をSVGに出す](examples/paths.rs)
- [GLSL](shaders/hand.frag) · [WGSL](shaders/hand.wgsl) · [同じ頂点から立体、等高線、点群を描く](tools/showcase.py)
- [C ABI](include/hand_motion.h) · [Python](tools/hand_native.py) · [静止姿勢とアニメーションのGLB出力](tools/export_glb.py)

WASM はブラウザ用の選択肢。下記のビルドで生成するオフラインデモは **dist/hand-motion.html**。WebGL 2 と WebAssembly が使えるブラウザで開く。

[運指と7つの演技](docs/dexterity.md) ・ [握りと両手の打鍵](docs/two-hands.md) ・ [実写の観察と時刻対応](docs/reference-v5.md) ・ [指先からの順動力学と検証結果](docs/drive.md) ・ [0.6の検証記録](results/verification.md)

## 触ってみる

初期状態は「両手でタイピング」。演技メニューの下部に筆記、スマホ、ピアノ、ドラムパッド、ミキサー、指のウェーブが並ぶ。「道具を表示」を外すと、指先が隠れる動きも確認できる。再生バーで止めて「無地の立体」と「シルエット」を切り替える。「握り・一本指・二本指」では「皮膚の伸縮によるシワ」を0〜1.5に調整できる。0でも浅い基底の溝と爪の縁は残る。

- **両手でタイピング**　手の付け根を台で支え、指を曲げ伸ばしして各段へ届かせる。次の打鍵と前の打鍵で1文字ずつ停止。左右の担当指、キーの沈み、推定荷重を表示する。両手の表示は皮膚・無地・シルエットに対応。シルエットは手だけを透過PNGにできる。
- **握り・一本指・二本指**　「握り切る」で1.333秒に停止する。親指が中指の外側に回ったところを横から確認できる。
- **前腕と指の連動**　手首を反らす、能動的に指を伸ばす、順に曲げる、脱力するという6秒間の試作。ドラッグで回転、ホイールで拡大、ダブルクリックで視点を戻す。
- **指で弾く**　接触位置と重心を表示し、0.19秒の中指の送り、0.32秒の親指だけの支持、0.54秒の受けを比べる。水色の矢印はペンが受ける力、赤は指先への反力。0.64秒には3指で支え、その後は持ち位置を少しずらす。初期位置への復帰は未達。摩擦係数を0.20に変えると同じ指令で取りこぼす。
- **旧版 · 接触力の指定**　質量12 g、長さ148 mm、半径5 mm、軸の中央からモデルの正軸側へ4 mmに重心がある。最初は0.45倍速。表示を「接触位置と重心」にすると、緑で接点、橙で重心とその履歴を表示する。再生バーで約0.27秒へ進めて中指の送り、0.37秒で親指だけの支持、0.59秒で人差し指の受けを確認できる。質量、重心、中指の力を変更すると最初から計算し直す。
- **内部表示**　初期値は「無地の立体」。骨格だけ、筋腱だけ、皮膚、皮膚の輪郭と内部を切り替えられる。赤は筋腹、白は腱や腱膜の近似色。筋肉欄は全部と個別35件を用意した。特に「深指屈筋」と「浅指屈筋」を切り替え、掌側から指の屈伸を見ると経路を比較しやすい。「皮膚の輪郭と内部」は内部を透視できるように深度をリセットして描く。貫通の検査には使えない。
- **手動操作**　手首を反らすと受動的に指が曲がる。各指の指令を負側へ調整すると連動に逆らって伸ばせる。「関節ごとの微調整」で15個の追加指令を調整する。「透過PNG」は現在のWebGL画面を透過で保存する。プレビュー用のシェーダーでは爪の厚み、間接光、皮膚の散乱を簡略化している。

- **親指の対立と母指球**　モード4。掌を正面にして、親指の根元が起きる過程と縦じわの深さを確認できる。

## 手の構造と指令

掌をくぼめると薬指側と小指側の中手骨がそれぞれの基部から動く。四指の関節ごとに基準姿勢の骨の方向と屈曲方向から軸を作る。開閉では深指屈筋・浅指屈筋・伸筋・手内筋の張力に、各関節でのモーメントアームを掛けてトルクにする。浅指屈筋のDIPへの直接作用はゼロ。親指は手根中手関節の滑り、斜めの回旋、長軸のひねりを組み合わせる。母指球の付着範囲と縦じわを同じ基準曲線から計算し、対立と皮膚の局所圧縮に応じて頂点を変位させる。筋の係数・関節中心は作画用の推定値。

手首は長さ64 mmの円弧でつなぎ、手と皮膚が同じ座標系を使う。指の関節間では骨の軸に対して側面と背面を別々に絞る。掌側は指腹に厚みを残し、爪の座面と末端の接触部を保つ。皮膚と筋腹の近さを基準姿勢で求めた assets/envelope.bin により、局所的な前腕の張りと掌の隆起を屈筋群・伸筋群・手内筋の動きに連動させる。

## 立体データと動きの関係

- [出典と利用条件](notices/anatomy.md) と [部品台帳](assets/atlas.csv)。BodyParts3D 4.3 の骨29部品、筋・腱を含む35部品を使用。部品単位で複数の筋を含む場合と、同じ筋の部位を分けた場合がある。筋の数を35と数えているわけではない。
- 骨は個別の剛体変換。前腕は橈骨と尺骨の回転を各骨に与え、手根骨は2列に分けて姿勢を近似する。筋肉は近傍の最大4本の参照枠に追随させ、筋群ごとの活動で筋腹の断面を調整する。色の境界は位置に基づく。手根骨同士の接触、腱鞘内での滑走、各筋線維の負荷、靭帯、筋膜、神経と血管は解いていない。皮膚と内部は別の原型から位置合わせした。
- Rust は atlas::Atlas::default() を用い、deform(&rig, &mut xyz) が内部の頂点を mm で返す。WASM は frame を先に呼び、同じモードの atlas_frame で内部の f32 xyz を取得する。atlas_data が指すデータは u32 の頂点数・三角形数・骨の三角形数、16個の f32 からなる各頂点のレコード、各三角形の u32 インデックス3個の順。バッファを保持するときは次の呼び出し前にコピーする。旧経路の線分出力も互換性のため残している。
- 映像と同じ動作のBlenderシーンではコレクション01〜04を切り替える。可視性とレンダーの両方を切り替えること。形状は144コマにベイクしてあり、骨と筋肉も個別のオブジェクト。動作を設計するときはRustか操作デモを使う。

## ペンと指先の関係

ペンのモード5は、[指先の位置](assets/fingertips.csv)を入力し、ペンの慣性と指腹の反力を同時に計算する。操作や再生速度の変更に依存しないよう、初期化時に物理ステップを計算している。

```rust
use hand_motion::{live::{Material, Performance}, Pen};
let clip = Performance::new(Pen::default(), Material::default(), 0);
let frame = clip.get(1536); // 0.640 s
let hand = frame.skeleton();
let loads = frame.state.reactions(&hand);
let thumb = frame.state.patches[0];
println!("{} N, {} kPa", thumb.load(), thumb.hit.pressure * 0.001);
assert_eq!(loads[0].force, -thumb.hit.force);
```

### 旧版のモード1

1. tools/plan.py は一回転して停止する終端条件と接触の順番を与え、重力、摩擦上限、到達範囲を含む逆動力学問題を解く。配布済みの assets/forces.csv は10 msごとの43区間で、親指、人差し指、中指の順に接触位置、法線方向角、垂直抗力、軸方向摩擦力を持つ。単位は10 mm、rad、1.2 N。軸方向摩擦力の絶対値は垂直抗力の0.52倍以下。再計画にはPythonとCasADiのIPOPTが必要。実行時には不要。
2. Rustの throw::Phase は重心の並進と軸の方位角・仰角を、陰的中点法で積分する。角度や重心の時系列をファイルから読む処理はない。送りと受けの力を適用する区間は0.22〜0.65秒。準備と持ち直しの間はregripで軸の移動と接点の掛け替えを指定し、重力と加速度から摩擦制約下の反力を近似する。この間は軌道を力から予測していない。ペン自身の長軸周りの回転は省略。指令は基準のペン用で、質量などを変えて指腹の到達範囲や受けの速度条件から外れると落下する。落下後の再衝突は扱わない。
3. trick::Trial は計画時の接点から3指の指腹位置を求め、関節鎖を逆運動学で合わせる。薬指と小指は退避と戻しに連動する。指腹の圧縮量と接触面積は球面の近似であり、平均圧力は垂直抗力をその面積で割った値。表示するNは摩擦を含む合力の大きさ。reactions() は指への反力と各関節中心に対するモーメントを返す。反力を筋の制御へ戻す閉ループ、任意のペンに対する自律的な握り直し、筋活動だけで技を獲得する機能は未実装。
4. 指腹の皮膚は接触方向に広げて軸との距離を投影補正する。無地版では細分化・爪・シワの変位の後に、軸と両端を包むカプセルの支持平面で各四角形を補正する。極端な手動姿勢では交差が残り得る。デモでは演技と手動操作を分けている。

全体の設計目標は [設計書](docs/design.ja.md)、今回の数値と限界は [運指と7つの演技](docs/dexterity.md) ・ [握りと両手の打鍵](docs/two-hands.md) ・ [指先からの順動力学と検証結果](docs/drive.md) ・ [0.6の検証記録](results/verification.md) に分けてある。

## Rust から使う

ローカル依存は Cargo.toml の dependencies に `hand-motion = { path = "../hand-rs" }` を追加する。右手系、+Y が指先側、+X が親指側、+Z が掌側。mm、秒、rad、N を使用する。

```rust
use hand_motion::{Body, Drive, State, Skeleton, Surface};
let body = Body::new(1.0, 0.1).unwrap();
let mut state = State::default();
let mesh = Surface::default();
state.advance(body, 2400, |t| Drive {
    wrist: -0.55 * t,
    curl: [0.05, 0.0, 0.0, 0.1, 0.2],
    ..Drive::default()
});
let positions = mesh.deform(&Skeleton::new(body, &state));
assert_eq!(positions.len(), 4224);
```

State::advance は絶対 tick を受け取る。1秒2400 tick。巻き戻す場合は以前に clone した State から再開する。State::step の外力は関節トルク N·mm。指は親指から小指の順。trick::Trial はペン試験用で、ほかの個体に自動適合しない。

## ビルドと再生成

`assets/skin.npz` は生成物のため Git の管理対象から除いている。初回の `python tools/bundle.py` が自動生成する。Blender でテクスチャを先に使う場合や 0.2〜0.5 のブランチを再現する場合は、プロジェクト直下で `python tools/skin_fields.py` を実行する。Rust のビルドと無地の立体にはこのファイルは不要。

Rust 1.100.1 で検証。HTML の再生成には Python、NumPy、SciPy、Pillow も使う。ソースの vendor と .cargo/config.toml により、導入済みのツールチェーンだけでオフラインビルドできる。WASM ターゲット未導入時は先に `rustup target add wasm32-unknown-unknown` を実行する。

```sh
cargo test --release --locked --offline
cargo build --release --offline --target wasm32-unknown-unknown
python tools/bundle.py
mkdir -p output
cargo run --release --offline --example bake -- output/study.bin
cargo run --release --offline --example turn -- output/turn
cargo run --release --offline --example loads > output/turn-loads.csv
cargo run --release --offline --example spin
cargo run --release --offline --example atlas -- output/atlas.bin
cargo run --release --offline --example gestures -- output/gestures
cargo run --release --offline --example gestures -- output/thumb thumb
cargo run --release --offline --example detail -- output/thumb
cargo run --release --offline --example detail -- output/turn
cargo run --release --offline --example detail -- output/gestures
cargo run --release --offline --example typing -- output/keys
node tools/check.mjs output output/keys
cargo run --release --offline --example studies -- output 30
node tools/check_studies.mjs output
```

WASM の利用例は tools/viewer.html と tools/check.mjs。reset(size, build, mass_g, balance_mm, middle_gain) で初期化する。標準値は (1, 0, 12, 4, 1)。ペン演技は標準体格用。control の 0–4 は手首・回旋・開き・対立・力み、5–9 は指、10–24 は各指の関節別調整。frame は線形メモリ中の f32 配列へのポインタを返し、頂点 xyz の後に軸の幾何中心 xyz、単位軸 xyz、重心 xyz、離脱フラグが続く。次に3指各5値（合力 N、平均圧力 kPa、接点 xyz）、線分数、各線分8値（種類、半径、始点 xyz、終点 xyz）、軌跡の点数、各点 xyz の順。モード0・1・3・4・5は絶対 tick、2は手動の増分 tick。モード切り替え時に reset を呼ぶ。モード5では続けて live_setup を呼ぶ。faces は四角形の u32 インデックスを返す。読み取り後に値を保持する場合は次の呼び出し前にコピーする。

## 無地と影を出力する

FineSkin::new(&skin, 2) で2回細分化する。poseの引数は制御頂点、シワの強さ、縮尺、対立量。ペン演技ではその後に contact::fit を適用する。WASMではframeの後にfine_frame(1)を呼ぶ。fine_count()頂点、fine_faces()の四角形はquads()の16倍。fine_material()の4成分は基準座標と掌側の重み。標準演技で検査するのは最終の細分化メッシュ。

ModernGL、EGL、NumPy、Pillow、FFmpegで以下を実行する。Blender用の2つのコマンドではBlender 4.3を使用した。シーンは100 fps、単位は0.1 m。皮膚は絶対シェイプキーでベイクされ、関節リグは含まない。

```sh
python tools/clay.py output/turn output/turn.mp4 --size 864 --fps 40 --span 218
python tools/clay.py output/gestures output/gestures.mp4 --size 800 --fps 24 --view -.26
python tools/clay.py output/turn output/mask.mp4 --size 2160 --fps 100 --span 218 --mask
python tools/clay.py output/thumb output/thumb.mp4 --size 800 --span 170 --view .24 --fps 24
python tools/fine_gap.py output/turn
blender -b --python-exit-code 1 -P tools/solid.py -- output/turn output/turn-solid.csv assert
python tools/verify_turn.py output/turn
blender -b --python-exit-code 1 -P tools/check_fine.py -- output/thumb
blender -b --python-exit-code 1 -P tools/check_fine.py -- output/turn
blender -b --python-exit-code 1 -P tools/check_fine.py -- output/gestures
blender -b --python-exit-code 1 -P tools/clay_blend.py -- output/turn output/turn-clay.blend
```

## 従来のテクスチャ版を出力する

この経路では旧来の粗いメッシュから別々に爪と皮膚を生成する。今回の交差検査の対象外。ペンの撮影には上の無地版を使う。

次のBlenderと内部比較用の経路は従来の制御メッシュを使用する。シワを細分化したメッシュで見るときは上記の無地版を使う。

Blender 4.3.2、NumPy、Pillow、Intel Open Image Denoise 2.5.1 の oidnDenoise、FFmpeg、Bash を使用。下記はプロジェクト直下で実行する。依存ツールは別途必要。上記の皮膚データを生成しておく。配布メッシュ自体を再構築する場合は [原本](notices/mesh.md) も用意する。

```sh
blender -b -t 8 -P tools/render.py -- output/study.bin output/study-src 960 8 0:144
blender -b -t 8 -P tools/render.py -- output/turn.bin output/turn-src 960 8 0:187
blender -b -t 8 -P tools/render.py -- output/study.bin output/still-src 1600 32 16
python tools/finish.py output/study-src output/study oidnDenoise
python tools/finish.py output/turn-src output/turn oidnDenoise
python tools/finish.py output/still-src output/still oidnDenoise
bash tools/encode.sh output/study 24
bash tools/encode.sh output/turn 24
```

tools/finish.py は既存の preview フレームをスキップする。演技や照明を更新した場合は出力先を変える。alpha は透過 PNG 連番、preview は背景合成済み。動画は alpha.mov と preview.mp4。ペンは 100 Hz でサンプルして 24 fps で再生する。本番の線形 EXR、独立した手とペンのマット、モーションブラーは未実装。

## Blenderでの再撮影

下記でカメラ、照明、マテリアル、テクスチャ、手と爪の相対シェイプキーを含む .blend が作れる。フレーム1はRustのサンプル0に対応し、各サンプル間を線形補間する。ペンは位置と回転のキーフレームを持つ。保存したシーンで動き自体を再計算するときは、Rustの入力を変更して再出力する。Blender内での操作用ボーンは含まない。シーンの出力設定は1920×1080、24 fps、64 samples。配布MOVは上記の低解像度の出力に外部のノイズ除去をかけている。

```sh
blender -b -t 4 --python-exit-code 1 -P tools/render.py -- output/study.bin output/scene 1920 32 0:144 --blend
blender -b -t 4 --python-exit-code 1 -P tools/render.py -- output/turn.bin output/scene 1920 32 0:187 --blend
blender -b output/scene/study.blend --python-exit-code 1 -P tools/check_blend.py -- output/study.bin
blender -b output/scene/turn.blend --python-exit-code 1 -P tools/check_blend.py -- output/turn.bin
```

## 出典

Blender Studio / community contributors の Human Base Meshes v1.4.1（CC0）に含まれる右手を加工。前腕は断面を補間して延長した。[出典・加工記録](notices/mesh.md) と [glam のライセンス](notices/glam-MIT.txt) を同梱。

## 内部構造と皮膚を同時に出力する

上記の study.bin、atlas.bin、scene/study.blend の生成後に実行する。比較動画はPython、NumPy、SciPy、ModernGL、EGL、Pillow、FFmpegを使用。Blender用のスクリプトは比較動画用のPython環境に依存しない。

```sh
python tools/compare.py output output/hand-layers.mp4 --scale 2 --height 900
python tools/compare.py output output/forearm-layers.mp4 --arm --scale 2 --height 1000
python tools/compare.py output output/back.png --scale 2 --height 1440 --roll 3.15 --frame 62
python tools/compare.py output output/palm.png --scale 2 --height 1440 --roll .02 --frame 58
python tools/envelope.py output
blender -b output/scene/study.blend -t 4 --python-exit-code 1 -P tools/blender_atlas.py -- output/atlas.bin output/scene/hand-anatomy.blend
blender -b output/scene/hand-anatomy.blend --python-exit-code 1 -P tools/check_atlas.py -- output/atlas.bin
```

アトラス自体を作り直す場合だけ、台帳と同一のOBJファイルを FJ番号.obj 形式で配置し、trimesh と SciPy を導入する。tools/fit_atlas.py にそのディレクトリを渡して一度実行し、study.bin と atlas.bin を再出力する。次に `python tools/calibrate.py output` と atlas.bin の再出力を1組として2回行う。最後にWASMとHTMLを再生成する。校正は内部の基準形状を上書きするので配布済みのファイルに追加実行しない。
