# 映像の再生成と Blender での撮影

手の動きを手早く 3D ソフトへ渡すには [GLB の書き出し](rendering.md#glb) を使ってください。ここでは計算結果をファイルに保存して再検証する手順と、無地・影・内部構造を撮影する手順を扱います。

## 計算結果を保存する

各コマンドはリポジトリのルートで実行します。Rust 1.100.1 で検証しています。WASM の比較には `wasm32-unknown-unknown` ターゲットと Node.js が必要です。[ブラウザデモの準備](viewer.md#起動) も参照してください。

`turn` は接触力を指定する旧版、`live` は指先の位置から運動を計算する版です。両方の結果を別々に保存します。

```sh
cargo test --release --locked --offline
cargo build --release --locked --offline --target wasm32-unknown-unknown
mkdir -p output
cargo run --release --locked --offline --example bake -- output/study.bin
cargo run --release --locked --offline --example turn -- output/turn
cargo run --release --locked --offline --example loads > output/turn-loads.csv
cargo run --release --locked --offline --example spin
cargo run --release --locked --offline --example atlas -- output/atlas.bin
cargo run --release --locked --offline --example gestures -- output/gestures
cargo run --release --locked --offline --example gestures -- output/thumb thumb
cargo run --release --locked --offline --example detail -- output/thumb
cargo run --release --locked --offline --example detail -- output/turn
cargo run --release --locked --offline --example detail -- output/gestures
cargo run --release --locked --offline --example typing -- output/typing
node tools/check.mjs output output/typing
cargo run --release --locked --offline --example studies -- output 30
node tools/check_studies.mjs output
cargo run --release --locked --offline --example live -- output/live
node tools/check_live.mjs output/live
cargo build --release --locked --offline --features native
python tools/check_native.py output output
```

最後の比較には Python と NumPy が必要です。[描画 API の検証結果](../results/rendering.md) に、比較する頂点と誤差を記載しています。

## 無地と影を出力する

FineSkin::new(&skin, 2) で2回細分化する。poseの引数は制御頂点、シワの強さ、縮尺、対立量。ペン演技ではその後に contact::fit を適用する。WASMではframeの後にfine_frame(1)を呼ぶ。fine_count()頂点、fine_faces()の四角形はquads()の16倍。fine_material()の4成分は基準座標と掌側の重み。標準演技で検査するのは最終の細分化メッシュ。

ModernGL、EGL、NumPy、Pillow、FFmpegで以下を実行する。Blender 用のコマンドではBlender 4.3を使用した。シーンは100 fps、単位は0.1 m。皮膚は絶対シェイプキーでベイクされ、関節リグは含まない。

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

この経路では制御メッシュから爪と皮膚を別々に生成します。細分化後のしわを確認する場合や交差を検査する場合は無地版を使います。

`assets/skin.npz` は生成物のため Git の管理対象から除いている。初回の [ブラウザデモのビルド](viewer.md#起動) が自動生成する。Blender でテクスチャを先に使う場合は、プロジェクト直下で `python tools/skin_fields.py` を実行する。Rust のビルドと無地の立体にはこのファイルは不要。

Blender 4.3.2、NumPy、Pillow、Intel Open Image Denoise 2.5.1 の oidnDenoise、FFmpeg、Bash を使用。下記はプロジェクト直下で実行する。依存ツールは別途必要。上記の皮膚データを生成しておく。配布メッシュ自体を再構築する場合は [原本](../notices/mesh.md) も用意する。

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

## README の動画と操作デモを更新する

「計算結果を保存する」で作成した `output` を指定します。Bash、Python、ModernGL、EGL、NumPy、SciPy、Pillow、DejaVu Sans、FFmpeg（libx264 と libwebp_anim）が必要です。動画の中間ファイルは `output/gallery`、ループする WebP は `docs/motion` に出力します。

```sh
bash tools/motion_gallery.sh output
```

[ブラウザデモ](viewer.md#起動) をビルドした後に、HTML と出典をまとめたダウンロード用 ZIP を作ります。最後のコマンドは Playwright、Pillow、Chromium がある環境での操作検査です。

```sh
python tools/demo_archive.py
python tools/check_viewer.py "$CHROMIUM"
```
