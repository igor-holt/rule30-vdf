# Colab GPU verification — 2026-12-22

Protocol disclosure: connection and GPU verification only. Blank notebook,
only `!nvidia-smi` run. No existing notebook/code opened, nothing purchased,
upgraded, or paid for.

- Account: holt.igor@gmail.com (Igor signed in himself via browser takeover,
  password + 2-Step Verification; Colab header confirmed the account, authuser=1)
- Notebook (original, in Drive): Untitled2.ipynb
  https://colab.research.google.com/drive/1FRwiJcIdHiDdZVd9u84jm6_lTUr9uihA?authuser=1
- Runtime menu enabled: T4, L4, G4, A100 GPUs; TPU v5e-1, TPU v6e-1. H100 disabled.
- A100 selected; at connect Colab reported A100 not available and connected L4
  instead, with no payment prompt. A100 access is enabled on this account;
  allocation that night was capacity-limited. [MEASURED]
- Connected GPU: NVIDIA L4, 23034 MiB, driver 580.82.07, CUDA 13.0.
  Runtime RAM 52.96 GB, disk 235.68 GB. [MEASURED, see nvidia-smi.txt]
- Contrast: 2026-11-10 personal account allocated A100-SXM4-40GB free;
  2026-12-09 business account (igor@kovachenterprises.com) had A100/L4
  paywalled, free T4 only.

Files: nvidia-smi.txt (full captured output), colab-gpu-verification.ipynb
(replica of the one-cell blank notebook with captured output; the original
lives at the Drive link above).
