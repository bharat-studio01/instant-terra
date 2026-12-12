<h1 align="center">Instant Terra - Terrain Generation and Erosion Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Instant Terra - procedural terrain, erosion simulation, real-time sculpting, open world design</i></p>

<p align="center"><img src="./assets/cover.png" alt="Instant Terra on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://bharat-studio01.github.io/instant-terra/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Instant Terra

Instant Terra is a terrain generation and sculpting application from QuadSpinner, built for level designers who need to author large open-world landscapes on Windows. It combines procedural noise generation, hydraulic and thermal erosion simulation, and real-time brush sculpting in a single non-destructive node graph.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD, 2.5 GHz | 8-core Intel or AMD, 3.5 GHz or higher |
| RAM | 8 GB | 32 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | DirectX 12 capable, 8 GB VRAM |
| Storage | 2 GB free space | 10 GB SSD free space |
| Terrain resolution | 1024 x 1024 heightmap | 8192 x 8192 heightmap or higher |

## Recipes

### Recipe 1: Generate a base mountain range from a noise node

Build a starting heightmap before any sculpting.

1. Create a new terrain and set the resolution in the New Terrain dialog.
2. Add a Perlin Noise node from the generator category and connect it to the output.
3. Adjust Scale and Octaves in the node properties until the ridge shapes read as mountains.
4. Insert a Curve node after the noise to remap low values flat and raise peaks.

**Gotcha:** Very high octave counts at 8192 resolution can stall the viewport, so lock the noise resolution before raising octaves.

### Recipe 2: Run hydraulic erosion without flattening ridges

Apply erosion that carves valleys while preserving sharp ridgelines.

1. Connect your heightmap into a Hydraulic Erosion node.
2. Lower the Sediment Amount and raise the Flow Rate to cut channels rather than deposit.
3. Enable the ridge preservation option if your node version exposes a mask input.
4. Compare before and after with the split-view preview toggle.

**Gotcha:** Erosion runs at the node's resolution, not the project resolution, so set the node resolution explicitly or detail is lost.

### Recipe 3: Blend a heightmap exported from another DCC tool

Merge an externally authored mesh heightmap with a procedural base.
​
1. Add a Heightmap Import node and load your 16-bit PNG or TIFF.
2. Feed both the imported map and the procedural terrain into a Blend node.
3. Choose Add, Max, or Mix as the blend mode and paint a mask to control the transition.
4. Bake the result back to the node graph output.
​
**Gotcha:** 8-bit source files band badly after erosion, so export your source heightmaps at 16-bit or 32-bit.

### Recipe 4: Paint a terrain mask by slope for material assignment

Produce a mask that selects steep faces for cliff materials.

1. Add a Slope Mask node and connect your terrain to its input.
2. Set the angle range and the falloff to isolate steep faces.
3. Combine the slope mask with a height mask using a Multiply or Max node.
4. Export the mask as a grayscale image for your material shader.

**Gotcha:** Slope is measured in degrees from horizontal, and small changes to the falloff width visibly shift the resulting mask.

### Recipe 5: Export a terrain plus masks for Unreal or Unity

Ship a heightmap and its companion masks into your engine.

1. Set the project resolution to match your target landscape size.
2. Add Export Heightmap and Export Mask nodes and connect the relevant upstream outputs.
3. Choose 16-bit PNG or R16 for the heightmap and 8-bit grayscale for masks.
4. Fill in the output folder and run the export.

**Gotcha:** Landscape import requires the heightmap resolution to line up with your engine terrain size, so confirm before exporting.

### Recipe 6: Build a reusable terrain template graph

Save a parameterized graph so new maps start from your defaults.

1. Replace fixed values with Parameter nodes for noise scale, erosion amount, and mask thresholds.
2. Name each parameter descriptively in the node properties.
3. Save the network as a terrain template from the File menu.
4. Open the template for a new project and adjust parameters only.

**Gotcha:** Parameters are stored with the template, so renaming a parameter breaks any downstream node still referencing the old name.

## FAQ

### Can I import heightmaps from World Machine or Gaea?

Yes. Use the Heightmap Import node with 16-bit or 32-bit PNG, TIFF, or RAW files. Match the resolution to your project settings before blending or eroding.

### Does Instant Terra support real-time sculpting on large terrains?

Yes. The sculpting brushes operate in the viewport at interactive speed, and the node graph remains live so procedural layers update as you paint.

### What file formats can I export?

Heightmaps and masks export as 16-bit PNG, 8-bit PNG, TIFF, RAW, and R16. Color and normal maps can also be written out for engine import.

### Can I use Instant Terra terrain inside Unreal Engine 5?

Yes. Export a heightmap at the resolution your Unreal landscape expects, then import it through the Landscape tool. Keep the exported resolution fixed to avoid scaling artifacts.

## Notes

Instant Terra is a commercial product of QuadSpinner. Windows is a trademark of Microsoft Corporation. Unreal Engine is a trademark of Epic Games, and Unity is a trademark of Unity Technologies. Refer to QuadSpinner documentation for licensing and version-specific behavior.

<!-- m:f38cb8e926 -->

