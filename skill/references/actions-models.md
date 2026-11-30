# Optional GUI-action models

Off unless the user asks for GUI action events. Do not pass
`--actions` unprompted.

When the user asks, and a GPU-backed runner is installed:

```
vts-extract check --fix --actions
```

That command prints the download plan and fetches nothing. Show the
plan to the user. Only then:

```
vts-extract check --fix --actions --yes
vts-extract extract <video> --out <bundle> --actions --actions-runner <program>
```

The weights are two public Qwen2.5-VL-7B checkpoints, about 16.6 GB
each (33.2 GB together). They are data for the runner, not code this
skill executes. `vts-extract` checks every file's sha256 before use
and refuses a mismatch.

| Role | Repository | Revision |
| --- | --- | --- |
| detector (stage 1) | `xlangai/VideoAgentTrek-IDM-s1-7B` | `72486e686eb22418c8d36162097d10e15c70d1ea` |
| parameterizer (stage 2) | `xlangai/VideoAgentTrek-IDM-s2-7B` | `bba5cb6531e5680c495c127f3eccbe7ae5d55d2b` |

Shard sha256 values, in order `model-00001` through `model-00005`:

Detector:

- `dd36014389956f0936b55ddb55827f11cbc351875c398395b0cffd418c75000e`
- `c423f81ed864f72ba18958eacd47d96df7189073fff91b0a61a738418d41195f`
- `1d51229c1580bf020b50efed54de6a8771ec9c0ea9cb2922affd2be9a2b6512b`
- `bf0ad048dd9226a0b87b38ebf82d81565e9de54423d11622f53f975c14479a00`
- `8406ec2c38de64d7ec30388c65851055b6b002d5d1675ee751946de1908cc885`

Parameterizer:

- `cfe0699106d158272eed379d763209e7baeafeb969cc8008f64ea2e35af69ff4`
- `d98928be49e8b3fb089d5e154eefa4936edf250de7d44f11dbd58a72a0df5f5a`
- `1aa18bcecace975645368ca429d2e764fb9f2b40941e0fa8e21a62fc9e59a1b7`
- `e1cc032c9764b36a8593575072577843db8c84eeec57f7fc109d7c44ed9da4de`
- `cac2607097dca466060fd3eb82faf49b39a37dba2108bdf99b8b4fe3241a23fe`

The smaller tokenizer and config files are pinned the same way inside
the extractor. Events are evidence of what was done, never coordinates
for a generated skill.
