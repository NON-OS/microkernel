# Test vectors

`nitrokey-udev-rules-1.0.0-r2.apk` is the community package of Alpine v3.20, byte
for byte, licensed CC0-1.0. `nitrokey-udev-rules-1.0.0-r2.json` holds its
record (P, V, C, S, L) as read from the community APKINDEX on 2026-10-24,
after the signature of that index verified under a key pinned in
userland/capsule_linux/keys/alpine/. The first member of the package is an
Alpine RSA signature over its control member, which test_auth.py checks
with rsa.py, so the verifier is tested against a real signature, not one
made here.
