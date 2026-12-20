# capsule_wm

## Role

`capsule_wm` owns window state for every running capsule on the desktop:
geometry, kind (normal / dialog / tooltip / popup), visibility, z-order,
focus, and lifecycle subscriptions. It does **not** own pixels. Apps register
their surface with the kernel registry, share the handle with the compositor
directly, and tell the wm only their (window_id, geometry, kind) so the wm can
answer authoritative questions like "which window owns the point under the
cursor".

```text
app   --SCENE_SUBMIT(handle, rect)-->  compositor
  \                                         ^
   \--OP_WINDOW_OPEN/MOVE/RESIZE-->  wm  --OP_FOCUS_SET-->/
                                          --OP_LIFECYCLE notify subscribers
```

## Parts

- [The microkernel contract, the IPC surface, stacking and focus](docs/ipc.md)
- [Notifications, tiling and the band at the foot of the screen](docs/screen.md)
