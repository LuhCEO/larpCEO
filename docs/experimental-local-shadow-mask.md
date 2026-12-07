# Experimental local-shadow mask decode (#2806)

This candidate is **off by default**. It is a focused High-only visual
experiment, not a gameplay-verified release or a general fix for all
shadow artifacts. Build with:

    cargo build --release -p larp --features experimental-local-shadow-mask

The executable refuses game execution unless explicitly opted in using
LARP_EXPERIMENTAL_LOCAL_SHADOW_MASK=1, --console series-x, the supported
title, and rt_local_shadows = high at launch. Do not change local shadow
quality while testing; restart with the normal executable for other settings.
Do not install this experimental binary as the ordinary game launcher.

The High quality capture showed that PoissonDisc writes an R8_UINT atlas
which tiled lighting reads unchanged. The upper two bits are temporal
classification and the low six are square-root visibility. The full-byte
lighting read needs (byte & 63)^2 / 3969 rather than byte/255.
The patch leaves classification, producer, history, denoising, light
strength and constant entries intact, and retains packed-nibble decoding
for the actual byte format. It changes the existing native-code rules for
240 precisely inspected material-program lengths/FNVs. No broader
shader translation code changes, so the per-program rule digest separates
affected shader cache entries only. No global cache purge.

The experiment does not yet establish a general per-resource runtime format
discriminator. It must not be enabled for default/Low, Medium, Ultra, or
arbitrary titles. Nine originally excluded consumers were found to have the same atlas load
and two visibility branches with a single extra no-op instruction. A later
character-shadow capture bound the filtered R8_UINT atlas to one of these
programs (8e7bd6d0b2ecdc6f). All nine now use the same decoder with a
72-byte replacement interval; the previous 231 rules are unchanged.
Other writers and other consumer layouts remain to be checked. Validate actual scenes
with moving lights, hair, transparency and cutscenes, then benchmark
genuine rendered frames at equivalent quality. Do not claim smoothness or
fidelity improvements until the visual and timing tests pass.
