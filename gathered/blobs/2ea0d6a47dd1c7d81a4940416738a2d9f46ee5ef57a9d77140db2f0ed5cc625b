# NU-PASS-1 amendment 1 (2026-12-14): the packet follows its band through the centre momentum

Committed alone, before the rerun.

**What was seen.** The first run (`nu_pass1_run` at 4b6a731a): G-CERT's nine gates green, each plant convicted (NU-DOSE-1's
seven; G-REF and G-MODE at `L = 32`). G-FREE red: on the first orbit's two packets the plane weight is NaN at every frame; on
the third orbit's two packets and the rest row the kernel's `w_t` equals the host's free `w_t` to `0.0000` of the bar
`n^2 eps t`, and the plant (the plane one cell on) is off by `8.5e7` to `8.8e8` bars. No line was read.

**The fault.** The stake builds each packet from "the band `e^(-i omega)` of `B_m`". On block `(0, 0)` the frame is
`B = exp(-i k1 sigma_y)`: at `k1 = 0` (`m = 0`, inside the first orbit's 13 momenta) `B = 1` and that band is undefined (the
host divides by `sin omega = 0`); across `k1 = 0` the band `e^(-i omega)` changes from one eigenvector of `sigma_y` to the
other, so its speed changes from `+1` to `-1` inside the packet. The packet of a pattern moving at `v1` follows one band
continuously through its centre momentum.

**The change.** `u_m` is the eigenvector of `B_m` with the larger overlap `|<u_c|u>|` with the centre's band vector `u_c`
(the band `e^(-i omega)` of `B_(m*)`), its phase set so that `<u_c|u_m>` is real and positive; where `B_m = +-1` (both
eigenvalues equal) `u_m = u_c`. On the third orbit and the rest row this is the band `e^(-i omega)` at every one of the 13
momenta, with that phase. **G-BAND** reads: every `|<u_c|u_m>| >= 2^(-1/2)` (the choice unambiguous). Its plant: the vector
at `j = +1` taken as the other eigenvector: its overlap falls under `2^(-1/2)`: convicted. Nothing else changes.
