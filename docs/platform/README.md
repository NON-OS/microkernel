# Platform

How a NONOS machine performs, measured on booted images.

- [Platform records](records.md): boot, install, Linux program start,
  network and storage, each with its command, target and last figure.
- [Desktop records](../desktop/records.md): input to photon, frame time per
  City look, app start and the City at 4K 60.

## Taking the figures

The figures come from `tools/nonos-records`, which boots a records image
under QEMU and reads the `[RECORD]` lines `capsule_records` prints, the
`[LAUNCH]` lines of Linux program starts typed into the Terminal, and, with
`--installed`, the storage figures of a system installed on a virtio-blk
disk. On a machine with KVM and 25 GB free:

```
make dev-image PROFILE=standard
make dev-image PROFILE=records
tools/nonos-records --runs 5 --linux 20 --installed --reinstall
```

`target/records/records.json` holds the median of each figure over the runs,
the lines of every run, the images' sha256, the commit, the host CPU and the
accelerator. Without KVM the tool runs under TCG and says the figures are not
records.

## Testing the tool

The parsing of the tool and figures are held on the host without a boot:

```
python3 -m pytest -q tools/nonos_records
```

On a 4-core cloud container: 15 passed in 0.6 s.
