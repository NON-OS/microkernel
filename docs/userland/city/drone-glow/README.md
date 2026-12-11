# The glow of a builder drone, only where the drone shows

The construction drones that circle a rising tower carry a lamp. A lamp
lights the pixel it is drawn on, and its glow reaches the bloom. The glow
used to be added to that pixel whether or not the drone was the nearest
thing there. A drone behind a
nearer building therefore lit the face of the building, and whether it did
depended on which of the two was drawn first. Now the glow goes only where
the drone itself shows (`city_neon/src/drones.rs`), whatever was drawn
first, which `city_proofs` holds in `tests/frames/drone_glow.rs`.

The crops below are the same 240 by 160 pixels of the Neon look at
958x497, the picture a 1080p window scales up, frame 316 of the recorded
16-agent log with the decoration moving. 3,402 of the 476,126 pixels differ of the frame, all in the magenta glow of hidden drones and the bloom
round it.

| Before | After | Pixels that differ |
|---|---|---|
| ![before](before.png) | ![after](after.png) | ![difference](difference.png) |
