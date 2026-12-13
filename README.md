# Hand Motion 0.3.0

肘付近から指先までの右手を動かす Rust ライブラリと WASM 試作。出力したメッシュを Blender で撮影できる。外部通信なしで動くデモは **dist/hand-motion.html**。WebGL 2 と WebAssembly が使えるブラウザで開く。

## 触ってみる

- **前腕と指の連動**　手首を反らす、能動的に指を伸ばす、順に曲げる、脱力するという6秒間の試作。ドラッグで回転、ホイールで拡大、ダブルクリックで視点を戻す。
- **親指の周りを一回転**　質量12 g、長さ148 mm、半径5 mm、軸の中央からペン先寄り4 mmに重心がある。最初は0.24倍速。表示を「接触位置と重心」にすると、緑で接点、橙で重心とその履歴を表示する。再生バーで約0.27秒へ進めて中指の送り、0.37秒で親指だけの支持、0.49秒で人差し指の受けを確認できる。質量、重心、中指の力を変更すると最初から計算し直す。
- **内部表示**　「骨格と関節」は各骨の長軸を太さのある形で表す。「骨格・筋腱の経路」は深層と浅層の屈筋、伸筋、手内筋の経路も重ねる。皮膚の内側の模式表示で、奥の骨や筋を見やすくするため手前の皮膚やペンによる遮蔽は省いている。
- **手動操作**　手首を反らすと受動的に指が曲がる。各指の指令を負側へ調整すると連動に逆らって伸ばせる。「関節ごとの微調整」で15個の追加指令を調整する。「透過PNG」は現在のWebGL画面を透過で保存する。プレビュー用のシェーダーでは爪の厚み、間接光、皮膚の散乱を簡略化している。

## 手の構造と指令

掌をくぼめると薬指側と小指側の中手骨がそれぞれの基部から動く。四指の関節ごとに基準姿勢の骨の方向と屈曲方向から軸を作る。開閉では深指屈筋・浅指屈筋・伸筋・手内筋の張力に、各関節でのモーメントアームを掛けてトルクにする。浅指屈筋のDIPへの直接作用はゼロ。親指は別の簡略化した対立・屈伸モデルを使う。筋の係数・関節中心は作画用の推定値。

手首は長さ64 mmの円弧でつなぎ、手と皮膚が同じ座標系を使う。手背の中手骨頭と腱の間のくぼみ、掌の母指球・小指球、前腕の張りが関節姿勢や筋活動に応じて変化する。筋腹と腱の立体は経路を示すためのもの。皮膚は材料座標に基づく局所変形で、筋と骨が皮下で互いに滑る体積計算や、手根骨同士の衝突は扱わない。

## ペンと指先の関係

1. tools/plan.py は一回転して停止する終端条件と接触の順番を与え、重力、摩擦上限、到達範囲を含む逆動力学問題を解く。配布済みの assets/forces.csv は10 msごとの32区間で、親指、人差し指、中指の順に接触位置、法線方向角、垂直抗力、軸方向摩擦力を持つ。単位は10 mm、rad、1.2 N。軸方向摩擦力の絶対値は垂直抗力の0.52倍以下。再計画にはPythonとCasADiのIPOPTが必要。実行時には不要。
2. Rustの throw::Phase は重心の並進と軸の方位角・仰角を、陰的中点法で積分する。角度や重心の時系列をファイルから読む処理はない。静止した予備動作と終端保持の間が0.22〜0.54秒の運動区間。ペン自身の長軸周りの回転は省略。指令は基準のペン用で、質量などを変えて指腹の到達範囲や受けの速度条件から外れると落下する。落下後の再衝突は扱わない。
3. trick::Trial は計画時の接点から3指の指腹位置を求め、関節鎖を逆運動学で合わせる。薬指と小指は退避と戻しに連動する。指腹の圧縮量と接触面積は球面の近似であり、平均圧力は垂直抗力をその面積で割った値。表示するNは摩擦を含む合力の大きさ。reactions() は指への反力と各関節中心に対するモーメントを返す。反力を筋の制御へ戻す閉ループ、任意のペンに対する自律的な握り直し、筋活動だけで技を獲得する機能は未実装。
4. 指腹の皮膚は接触方向に広げて軸との距離を投影補正する。爪は細分化後に重ね、軸の近くで浮き上がりを抑える。極端な手動姿勢では交差が残り得る。デモでは演技と手動操作を分けている。

全体の設計目標は [設計書](docs/design.ja.md)、今回の数値と限界は [検証記録](results/verification.md) に分けてある。

## Rust から使う

ローカル依存は Cargo.toml の dependencies に `hand-motion = { path = "../hand-motion" }` を追加する。右手系、+Y が指先側、+X が親指側、+Z が掌側。mm、秒、rad、N を使用する。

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

Rust 1.100.1 で検証。HTML の再生成には Python、NumPy、Pillow も使う。ソースの vendor と .cargo/config.toml により、導入済みのツールチェーンだけでオフラインビルドできる。WASM ターゲット未導入時は先に `rustup target add wasm32-unknown-unknown` を実行する。

```sh
cargo test --locked --offline
cargo build --release --offline --target wasm32-unknown-unknown
python tools/bundle.py
mkdir -p output
cargo run --release --offline --example bake -- output/study.bin
cargo run --release --offline --example turn -- output/turn
cargo run --release --offline --example loads > output/turn-loads.csv
cargo run --release --offline --example spin
node tools/check.mjs output
```

WASM の利用例は tools/viewer.html と tools/check.mjs。reset(size, build, mass_g, balance_mm, middle_gain) で初期化する。標準値は (1, 0, 12, 4, 1)。ペン演技は標準体格用。control の 0–4 は手首・回旋・開き・対立・力み、5–9 は指、10–24 は各指の関節別調整。frame は線形メモリ中の f32 配列へのポインタを返し、頂点 xyz の後に軸の幾何中心 xyz、単位軸 xyz、重心 xyz、離脱フラグが続く。次に3指各5値（合力 N、平均圧力 kPa、接点 xyz）、線分数、各線分8値（種類、半径、始点 xyz、終点 xyz）、軌跡の点数、各点 xyz の順。モード0と1は絶対 tick、2は手動の増分 tick。モード切り替え時に reset を呼ぶ。faces は四角形の u32 インデックスを返す。読み取り後に値を保持する場合は次の呼び出し前にコピーする。

## 映像素材を出力する

Blender 4.3.2、NumPy、Pillow、Intel Open Image Denoise 2.5.1 の oidnDenoise、FFmpeg、Bash を使用。下記はプロジェクト直下で実行する。依存ツールは別途必要。配布メッシュの作り直しにだけ SciPy と [原本](notices/mesh.md) が必要になる。

```sh
blender -b -t 8 -P tools/render.py -- output/study.bin output/study-src 960 8 0:144
blender -b -t 8 -P tools/render.py -- output/turn.bin output/turn-src 960 8 0:84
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
blender -b -t 4 --python-exit-code 1 -P tools/render.py -- output/turn.bin output/scene 1920 32 0:84 --blend
blender -b output/scene/study.blend --python-exit-code 1 -P tools/check_blend.py -- output/study.bin
blender -b output/scene/turn.blend --python-exit-code 1 -P tools/check_blend.py -- output/turn.bin
```

## 出典

Blender Studio / community contributors の Human Base Meshes v1.4.1（CC0）に含まれる右手を加工。前腕は断面を補間して延長した。[出典・加工記録](notices/mesh.md) と [glam のライセンス](notices/glam-MIT.txt) を同梱。
