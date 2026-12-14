# hand-rs

手と前腕の動きを映像に使うための Rust ライブラリです。タイピングや筆記など11種類の動きから、好きな時刻の手を取り出せます。手首や指を自分で動かして、形や軌跡を描くこともできます。

**[操作デモをダウンロード](https://github.com/rebuildup/hand-rs/raw/refs/heads/release-0-10-0/demo/hand-motion.zip)** · [操作ガイド](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/viewer.md) · [開発版のソース](https://github.com/rebuildup/hand-rs/tree/release-0-10-0) · [Rust API](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/rendering.md)

![タイピングを3視点で同期再生。左は両手、右上は右手、右下は左手。押したキーがオレンジに変わる](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/motion/typing.webp)

左は両手の動き、右上と右下はそれぞれ右手と左手の指先です。デモでは「次の打鍵」で止めて、押したキーが沈む深さと、隣の指が次の打鍵に備える様子を見比べられます。

ZIP を展開し、**`hand-motion.html`** をブラウザで開いてください。WebGL 2 と WebAssembly に対応していれば、ビルドもサーバーも不要です。

## 指先と道具の動きを合わせる

![左から、ペンで線を引く、スマホを2本指で拡大する、ピアノで和音を弾く](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/motion/tasks.webp)

左から筆記、スマホ、ピアノ。ペンが紙を離れる瞬間や、和音を押さえる指の形を「3視点」で確認できます。「道具を表示」を外すと手だけを観察できます。[手の動きを GLB で Blender に渡す](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/rendering.md#glb)

## 立体と影を見比べる

![親指のまわりでペンを一回転させる動き。同じフレームの立体とシルエット](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/motion/pen.webp)

ペン回しを0.4倍速で再生しています。「表示比較」では、指からペンに加わる力と、影にしたときの輪郭も見られます。摩擦係数を0.52から0.20に下げると、同じ指の動きでもペンを取りこぼします。[接触の計算と限界](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/drive.md)

## 骨から皮膚まで動きを追う

![前腕と指の屈伸。左から骨格、骨格と筋腱、皮膚](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/motion/anatomy.webp)

「前腕」や「握り」で「表示比較」を選ぶと、表面と内部を同じ角度で回せます。筋肉を一つ選んで、指を曲げたときに腱がどこを通るかも確認できます。

骨・筋腱の形状とその可視化は [BodyParts3D © DBCLS](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/notices/anatomy.md) を加工したものです（[CC BY-SA 2.1 Japan](https://creativecommons.org/licenses/by-sa/2.1/jp/)）。

## 同じ動きを別の表現に使う

![指のウェーブを無地の立体、等高線、点群で同時に描く](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/motion/styles.webp)

左から立体、等高線、点群。中央の線は変形前の座標を使うため、指を曲げても皮膚の同じ場所を通ります。点群は OpenGL の作例です。[描画コード](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/tools/showcase.py) · [GLSL](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/shaders/hand.frag) · [WGSL](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/shaders/hand.wgsl)

## Rust で指先の軌跡を描く

正式リリース前のため、ソースは `release-0-10-0` ブランチにあります。Rust と Cargo を用意して実行してください。

```sh
git clone --branch release-0-10-0 https://github.com/rebuildup/hand-rs.git
cd hand-rs
cargo run --release --locked --offline --example paths > fingers.svg
```

`fingers.svg` をブラウザで開くと、指ごとに色分けした軌跡が表示されます。

[GLSL・WGSL の例](https://github.com/rebuildup/hand-rs/tree/release-0-10-0/shaders) · [Blender 用の GLB 出力](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/rendering.md#glb) · [検証結果と制約](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/results/rendering.md) · [データの出典](https://github.com/rebuildup/hand-rs/tree/release-0-10-0/notices)
