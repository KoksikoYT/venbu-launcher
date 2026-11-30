# Reproducible benchmark protocol
1. Compare the same Minecraft version, world, seed, resource packs, mod versions, Java version, heap and graphics settings. Disable background downloads; record resolution, FPS cap, VSync, CPU/GPU, driver and RAM.
2. Keep the same route, camera movement and weather conditions in a local test world. Warm up for 2 minutes and record 5 minutes, three runs per configuration. Alternate configuration order to reduce thermal/cache bias.
3. For an A/B test of adaptive Core, compare the same initial settings with adaptive on/off; for different launchers compare the same mods, not different presets. Do not compare interpolated/estimated FPS with measured FPS.
4. Use an independent frame-time capture tool for full-session FPS and global 1%/0.1% lows, and an external hardware monitor for CPU/GPU/RAM. Venbu CSV is periodic three-second Core windows, not a continuous frame-time trace.
5. Keep original results and disclose uncertainty. No performance gain is asserted until measurements exist.
