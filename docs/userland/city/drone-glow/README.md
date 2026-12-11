# The glow of a builder drone, only where the drone shows

The construction drones that circle a rising tower carry a lamp. A lamp
lights the pixel it is drawn on, and its glow reaches the bloom. The glow
goes only where the drone itself shows (`city_neon/src/drones.rs`): a
drone behind a nearer building never lights the face of that building,
whatever was drawn first, which `city_proofs` holds in
`tests/frames/drone_glow.rs`.

The crops below are the same 240 by 160 pixels of the Neon look at
958x497, the picture a 1080p window scales up, frame 316 of the recorded
16-agent log with the decoration moving. 3,402 of the 476,126 pixels differ of the frame, all in the magenta glow of hidden drones and the bloom
round it.

| Before | After | Pixels that differ |
|---|---|---|
| ![before](before.png) | ![after](after.png) | ![difference](difference.png) |
