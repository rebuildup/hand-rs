# hand-rs

手と前腕の動きを映像に使うための Rust ライブラリです。手首と指の連動や皮膚の変形を計算し、関節の座標と三角形メッシュを返します。

**[開発版 0.10.0 のソースと使い方](https://github.com/rebuildup/hand-rs/tree/release-0-10-0)** · [Rust API](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/rendering.md) · [ブラウザデモの起動手順](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/viewer.md)

![同じ右手の姿勢を無地の立体、等高線、点群で描いた例](https://raw.githubusercontent.com/rebuildup/hand-rs/release-0-10-0/docs/hand-renderers.webp)

左から立体、等高線、点群。同じ手の頂点を使い、描き方だけを変えています。

## 試してみる

タイピング、筆記、ピアノ、ペン回しなど11種類の動きのほか、自分で手首や指を動かすこともできます。次の例では、5本の指を少しずつ時間をずらして曲げ、その軌跡を SVG に書き出します。

Rust と Cargo を用意し、開発中の `release-0-10-0` ブランチを取得します。

```sh
git clone --branch release-0-10-0 https://github.com/rebuildup/hand-rs.git
cd hand-rs
cargo run --release --locked --offline --example paths > fingers.svg
```

`fingers.svg` をブラウザで開くと、指ごとに色分けした軌跡が表示されます。

[GLSL・WGSL の例](https://github.com/rebuildup/hand-rs/tree/release-0-10-0/shaders) · [Blender 用の GLB 出力](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/docs/rendering.md#glb) · [検証結果と制約](https://github.com/rebuildup/hand-rs/blob/release-0-10-0/results/rendering.md) · [データの出典](https://github.com/rebuildup/hand-rs/tree/release-0-10-0/notices)
