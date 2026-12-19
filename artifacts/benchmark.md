| Delay steps (trace rows) | Work time | Proof generation | Verify time (median) | Proof size |
|--------------------------|-----------|------------------|----------------------|------------|
| 1,024 | 3.46 ms | 510.59 ms | 7.63 ms | 304.3 KiB |
| 4,096 | 19.93 ms | 3.094 s | 9.89 ms | 345.4 KiB |
| 16,384 | 70.75 ms | 11.716 s | 10.83 ms | 381.5 KiB |
| 65,536 | 326.29 ms | 48.758 s | 15.24 ms | 434.8 KiB |


Machine: INTEL(R) XEON(R) PLATINUM 8573C, 9 vCPU, 9.7 GiB RAM
rustc: rustc 1.100.1 (20ddd0171 2026-11-25)
Profile: rule30-vdf/winterfell/sha3-256/v2. Options: queries=96 blowup=16 grinding=0 extension=Quadratic cells=64
Method: one trace build, one proof, then 19 timed verifications after one warmup. Verify figures are the median.
