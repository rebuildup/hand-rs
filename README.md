# Hand Motion 0.2.0

肘付近から指先までの右手を動かす Rust ライブラリと WASM 試作。出力したメッシュを Blender で撮影できる。外部通信なしで動くデモは **dist/hand-motion.html**。WebGL 2 と WebAssembly が使えるブラウザで開く。

## 触ってみる

- **前腕と指の連動**　手首を反らす、能動的に指を伸ばす、順に曲げる、脱力するという6秒間の試作。ドラッグで回転、ホイールで拡大、ダブルクリックで視点を戻す。
- **ペンの回転**　弾く時間50 ms、受ける時刻560 ms で一周。受けを500 msに変えると半周で止まる。ペンの質量12 g、長さ148 mm、半径5 mm。シミュレーション1.4秒を初期値0.4倍速で表示する。
- **手動操作**　手首を反らすと受動的に指が曲がる。各指の指令を負側へ調整すると連動に逆らって伸ばせる。「関節ごとの微調整」で15個の追加指令を調整する。「透過PNG」は現在のWebGL画面を透過で保存する。プレビュー用のシェーダーでは爪の厚み、間接光、皮膚の散乱を簡略化している。

## 手首と皮膚の変更

手首の中心線を長さ64 mmの円弧とし、軸に直交する断面を回す。手の骨格、指の付け根、皮膚が同じ円弧の終点と向きを使う。指の関節では回転を補間し、掌から水かきにかけて周辺の辺の向きと長さを反復調整する。親指の対立には曲げ量に応じた制限を設けた。これはアニメーション用の近似で、個々の手根骨の接触は解いていない。

Blenderでは手の甲と掌に別々の色と高さの分布を与えた。素材座標を基準姿勢に固定し、動きに合わせて皮膚の模様を追従させる。爪は細分化後の皮膚を基準に配置し、フレームごとに位置と法線を再取得する。

## 実装範囲

前腕の回旋、各指3つの曲げ自由度、親指対立、掌のくぼみ、隣接指の連動、各指の屈筋・伸筋をまとめた張力モデルを使う。体格の指定が外形と力学係数の両方に作用する。関節中心や筋力係数は作画用の推定値。筋や腱を実測に沿って個別に復元する段階には達していない。

ペンは重力と指との接触で運動する。親指に重心を合わせる初期配置に、人差し指と中指の対称な軌道を与え、逆運動学で両指を追従させる。角度の直接指定や吸着は使わない。指は動く球形の接触面で、反力による指側の動き直しは未実装。接触圧は球面の近似面積を使う平均値。回転中心の移動を伴う一般的なノーマル、筋活動からの自律的な技の獲得、任意の再把持は今後の課題。極端な手動姿勢での貫通や手首の折れ、接触面と見える皮膚の差が残り得る。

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
node tools/check.mjs output
```

WASM の利用例は tools/viewer.html と tools/check.mjs。reset で個体・ペンの条件を初期化する。control の 0–4 は手首・回旋・開き・対立・力み、5–9 は指、10–24 は各指の関節別調整。frame は線形メモリ中の f32 配列へのポインタを返し、頂点 xyz の後にペン中心 xyz と単位軸 xyz が続く。モード0と1は絶対 tick、2は手動の増分 tick。モード切り替え時に reset を呼ぶ。faces は四角形の u32 インデックスを返す。読み取り後に値を保持する場合は次の呼び出し前にコピーする。

## 映像素材を出力する

Blender 4.3.2、NumPy、Pillow、Intel Open Image Denoise 2.5.1 の oidnDenoise、FFmpeg、Bash を使用。下記はプロジェクト直下で実行する。依存ツールは別途必要。配布メッシュの作り直しにだけ SciPy と [原本](notices/mesh.md) が必要になる。

```sh
blender -b -t 8 -P tools/render.py -- output/study.bin output/study-src 1152 10 0:144
blender -b -t 8 -P tools/render.py -- output/turn.bin output/turn-src 1024 10 0:84
blender -b -t 8 -P tools/render.py -- output/study.bin output/still-src 1920 32 19
python tools/finish.py output/study-src output/study oidnDenoise
python tools/finish.py output/turn-src output/turn oidnDenoise
python tools/finish.py output/still-src output/still oidnDenoise
bash tools/encode.sh output/study 24
bash tools/encode.sh output/turn 24
```

tools/finish.py は既存の preview フレームをスキップする。演技や照明を更新した場合は出力先を変える。alpha は透過 PNG 連番、preview は背景合成済み。動画は alpha.mov と preview.mp4。ペンは 60 Hz でサンプルして 24 fps で再生する。本番の線形 EXR、独立した手とペンのマット、モーションブラーは未実装。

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
