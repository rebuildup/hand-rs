# Right-hand surface

Hand - Realistic, Human Base Meshes v1.4.1 by Blender Studio and community contributors. CC0 1.0.

- [Source record](https://github.com/blender/blender/blob/4c4293010c2e21122b54681cd22556b727efbb11/release/ios/starter_assets/sources/SOURCES.md)
- [Download](https://mirror.blender.org/demo/asset-bundles/human-base-meshes/human-base-meshes-bundle-v1.4.1.zip)
- [CC0](https://creativecommons.org/publicdomain/zero/1.0/)
- Source ZIP SHA-256 `811f43accbb31a88266d932f8f5563b2d13586fca0ba2693aad1f5fe582b3515`
- Derived right.bin SHA-256 `a94fc00a3d875495337176b92eee0a81bbb8414081939fa26af5aa742b36fa2e`

Changes include level 1 evaluation, local frame conversion, cutting and extending the forearm, a proximal cap, harmonic digit weights, anatomical relief, local smoothing and two color masks. The measurements, joint paths and force coefficients are illustrative. No medical scan or proprietary parametric body database is distributed here.

To regenerate, open the extracted human_base_meshes_bundle.blend with Blender 4.3.2 from the project directory. Run the included scripts on this trusted input only.

```sh
blender -b /path/to/human_base_meshes_bundle.blend -P tools/extract.py
python tools/prepare.py
python tools/skin_fields.py
```

The shipped mesh avoids the need to download Blender assets to compile Rust. The browser binary includes glam 0.30.10, see glam-MIT.txt.

The procedural charts in assets/skin.npz use NumPy and SciPy. Channels RGB contain linear base color and A stores height. The WebGL bundle downsamples them in memory.
