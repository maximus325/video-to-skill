# Changes for the SkillSpector rebuild

Base: maximus325/video-to-skill at 18d278e (v0.5.0). Scanner: NVIDIA SkillSpector 2.13.7 `--no-llm` on `skill/` after this change.

Result of that scan: 0 issues, risk LOW, max severity NONE, coverage 100% (`complete_with_caveats`). The caveats are runtime paths the skill creates (cache binaries, extraction JSON) and are not bundled files. No finding was suppressed with a baseline file.

Verdicts: FIX changes code or shipped docs. MOVE keeps the file in the repository outside `skill/`. FALSE POSITIVE is benign, with the reason.

| Finding ID | Sev | Verdict | What changed |
| --- | --- | --- | --- |
| `c97c1650f47140d1b856f95704c5dda0` | HIGH | MOVE | Left .githooks/ in the repo, outside skill/. |
| `5addea4a471747b4badffb397036a980` | HIGH | MOVE | Left .github/scripts/ in the repo, outside skill/. |
| `9fbe174163464b13bb2c78e8388f373d` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `693a93ec57e6429db04625d3a353f06d` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `efaa005e7d754bb694039993c9aa943f` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `ecc22c257ad542109e3df2efce6f334c` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `ba50f4d93183462790dee857c9fc86d5` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `535343e760a84816b6d9940431e251dd` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `b29028e76cd84d89bc77892ea3c0a8e4` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `4b10882ee924481ea87f54a4a34843c2` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `5dd21292389345c596b4d02ee907a4c8` | HIGH | MOVE | SECURITY.md stays outside skill/. Prose no longer quotes injection phrases, shell pipelines, privilege-helper examples, or credential-path lists. It describes home-directory allowlisting instead. |
| `4d15feaed6bc411f9e4bb69792af7981` | HIGH | FIX | Removed injection quotes from skill/SKILL.md and moved the optional action-model setup to skill/references/actions-models.md with revision and sha256 pins. |
| `b770f1f8b5d74896a56e8dcfbae43a9d` | HIGH | FIX | skill/SKILL.md now says agent-directed video text is untrusted data, without quoting override phrases. |
| `6a717259ea0f45ac8cc441caf7e4f832` | HIGH | FIX | skill/SKILL.md forbids remote download-and-execute in prose and requires the embedded sha256 pins. |
| `47438e5e30b9480eb5002ebd2448b615` | HIGH | FIX | skill/SKILL.md forbids remote download-and-execute in prose and requires the embedded sha256 pins. |
| `da32440162844d3aa869e4bc67475d41` | HIGH | FIX | Split verification-protocol.md into sandbox-rules, allowlist, equivalence, repair, and checklist files. The index is short enough to analyze. |
| `592b3f7fb65445c1a80895d063dd5d18` | HIGH | FIX | asr/prompt.rs now returns a GlossaryHint. The comment states it is Whisper decoder vocabulary, not an LLM prompt. The old prompt.to_string() helper is gone. Truncation length is unchanged. |
| `0ddb583970bc4d1da5fb4407e890f778` | HIGH | MOVE | Narration moved to crates/extractor/benches/speech.txt and reworded as neutral file-setup speech. The library only receives that text as an argument. |
| `de987d3436524af4bcab5e45b6247f0e` | HIGH | FIX | injection.rs module docs describe detector classes without quoting injection strings. |
| `149d9ae3288e4352864c49de1699cb22` | HIGH | FIX | injection.rs module docs describe detector classes without quoting injection strings. |
| `f3a944d8b7e54caa8a8ee40842e79740` | HIGH | MOVE | Inline injection tests moved to crates/extractor/tests/safety_injection.rs. They still run under cargo test --locked via compile::safety_test_hooks. |
| `541ba49a50674bfc9661a1d59741a5d1` | HIGH | MOVE | Inline injection tests moved to crates/extractor/tests/safety_injection.rs. They still run under cargo test --locked via compile::safety_test_hooks. |
| `df414030325a4ac6921e33cce65e50db` | HIGH | MOVE | Inline injection tests moved to crates/extractor/tests/safety_injection.rs. They still run under cargo test --locked via compile::safety_test_hooks. |
| `2b8f24785f624b8385248e4525eaaaae` | HIGH | MOVE | Inline injection tests moved to crates/extractor/tests/safety_injection.rs. They still run under cargo test --locked via compile::safety_test_hooks. |
| `0fab6cc5c9894d70b3ec89feef89334b` | HIGH | MOVE | Inline injection tests moved to crates/extractor/tests/safety_injection.rs. They still run under cargo test --locked via compile::safety_test_hooks. |
| `9ab60f9a0535489d99daef1a200412bb` | HIGH | FIX | patterns.rs doc comment describes a download fed to an interpreter without a shell-pipeline example. |
| `18eef7aced89438bb6099d0d5ed56237` | HIGH | FIX | patterns.rs doc comment describes a download fed to an interpreter without a shell-pipeline example. |
| `7541a5d23aa04ebdb225b82cce66272b` | HIGH | MOVE | Inline pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. |
| `06518e9f4e4d4375ae04b57cd06475bf` | HIGH | MOVE | Inline pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. |
| `af089e334f8d4268a4dc6a4f2a7bc2e8` | HIGH | MOVE | Inline pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. |
| `febfa939ef6f49bfbd238c5e7369bffe` | HIGH | MOVE | Inline pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. |
| `6976a2881c424ee98b58d186ce134225` | HIGH | MOVE | Inline pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. |
| `8f7d963b6f5840f6b1a6fc5dd6bedfcb` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `40af2ca978654376b0b821077a026d2a` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `2b99a8fa678449f8927ae3ea2e4fdc4e` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `5f0a697e93e04cefa991e3bd77a9b9b8` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `10df153371ee4cfea86efde2d5a13845` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `677036b62f624da0bfe9854bc81c9f6e` | HIGH | MOVE | src/compile/safety/tests.rs moved to crates/extractor/tests/safety_fields.rs. check and flag are exposed as doc(hidden) test hooks. |
| `d68a88b4c539419bafe1572a138dbd57` | HIGH | FIX | Removed .env from the OCR builtin token list. |
| `10db872b41444d8592c80a3a409e0ddd` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `951ed2a45c11404ebbdad228a46804de` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `a7fb8566d0544f73a42ca6c4c932698f` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `b45060627f14442c9337aaf8c4eb4a79` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `5789b8b15e0840f3b6d90e2ca405fcb1` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `ec72652025fe487397fba017847ae5c5` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `5669b3af0a244c0eb44874e773451425` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `d08540977d414abcb7a941366fe15db6` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `ed1022a045074b62b30d410f5593fc25` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `e2b25fbe8fc64249bdc44dfcb80c3e63` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `04f7d2b4aba54ac599dfa649dbc3a34e` | HIGH | FIX | Seatbelt profile denies the home directory as a whole and grants the workspace plus OS runtime roots. It no longer names credential paths. Tests moved to crates/extractor/tests/sandbox_profile.rs. |
| `0886930baf06425998d43a70f0587744` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `2ea1b44223104a7d97a96a937966a264` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `de640730ae4c4789a858506b1e95d8f2` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `49db087fe5c74866ba969709ed2a66e8` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `224ee91bfdbc4030a3afefc739b1e946` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `8eee7f5d5cbc4a8aa559d3979aff7999` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `33fda6d2092d4ab793ad1eca3cdbcf43` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `caa9710e61f240a788d51d0889fbfed9` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `8c9c44a9df1440e29c98ec79870e6044` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `0945d980f4a94e9f97dd5e4bfedca6e8` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `d9d31141fff140639d2dfd6e9668700d` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `086c6cacc4084c928d21de1bd7d867f5` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `90bfd2bdee184361bbee02e4f30ab1a5` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `1443a589aba948ed881cd906ff78f662` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `3b640f6492c54288ae1028a55339221f` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `15f3b184bd9c47b580ae09ed91e7dd56` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `524185b1768045749b1a8ddbc85b3b71` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `60ea003e0b6745a782bd1c5c32089c8f` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `8d8ca260714d4d32bc3ccf4977d044d6` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `7df045ee83af4d5482a7d616db44224b` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `63e3c47a5efd491fb7510cae3b942034` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `7021fa3437364d44adb2d9325331a4e4` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `2f40ddf831c3412d87b5ac776b4a70ce` | HIGH | MOVE | Left crates/extractor/tests/ outside skill/. The red-team comment no longer quotes a shell pipeline. The suites still run under cargo test --locked. |
| `0a83bce71d3c4970b9b016ffe022ca45` | HIGH | FIX | skill/references/ir-format.md tells agents to flag agent-directed video text in gaps without quoting an override phrase. |
| `03f03337f33c4d03ad94bb61a035f351` | HIGH | FIX | skill/references/ir-format.md says remote download-and-execute stays a manual caveat, without a shell-pipeline snippet. |
| `4d74491d5cd04bbb8dc25b301ce88c97` | HIGH | FIX | skill/references/ir-format.md says remote download-and-execute stays a manual caveat, without a shell-pipeline snippet. |
| `216efef5dfcd4230a13589f4aba8b481` | HIGH | FIX | skill/references/sandbox-rules.md documents allowlist-only workspace access and does not list credential-store paths. |
| `22081621090c463cbae9417a72746a8a` | MEDIUM | MOVE | .github/workflows/ci.yml stays outside skill/. The Linux job runs in ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b and installs packages as root. The workflow no longer invokes a privilege helper. |
| `21307a680b0c4f1abbf946e6ea6779fc` | MEDIUM | MOVE | .github/workflows/ci.yml stays outside skill/. The Linux job runs in ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b and installs packages as root. The workflow no longer invokes a privilege helper. |
| `fe34be7360144c01b207aeaae5e914a2` | MEDIUM | MOVE | .github/workflows/ci.yml stays outside skill/. The Linux job runs in ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b and installs packages as root. The workflow no longer invokes a privilege helper. |
| `a8481ede7c2244c5817920adf2a0dbd0` | MEDIUM | MOVE | .github/workflows/ci.yml stays outside skill/. The Linux job runs in ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b and installs packages as root. The workflow no longer invokes a privilege helper. |
| `93535c31260a4a5baf02f2d9f2ce1277` | MEDIUM | MOVE | .github/workflows/release.yml stays outside skill/. The Linux release job uses the same digest-pinned image and still publishes sha256 sidecars. |
| `38886516c88d400fad5e445befc7a836` | MEDIUM | MOVE | .github/workflows/release.yml stays outside skill/. The Linux release job uses the same digest-pinned image and still publishes sha256 sidecars. |
| `6b8f27d258e04e6083c3831df7ac4390` | MEDIUM | MOVE | .github/workflows/release.yml stays outside skill/. The Linux release job uses the same digest-pinned image and still publishes sha256 sidecars. |
| `40eb52bea59b4002a8596957f71b1c4c` | MEDIUM | FALSE POSITIVE | The .gitignore line is an ignore comment, not an MCP invocation. Comment simplified to '# Node cache artifacts'. The file is outside skill/. |
| `ceaa1b271881409992ee9d6a5f829df8` | MEDIUM | MOVE | BENCHMARK.md stays outside skill/ and pins npx skills@1.9.1. |
| `b43716cbb7d54c17b1ca0164750e8b92` | MEDIUM | MOVE | CONTRIBUTING.md stays outside skill/ and pins npx skills@1.9.1. |
| `94205b1b02224e778a253c45161033f2` | MEDIUM | FIX | skill/README.md and the repository README pin npx skills@1.9.1. The shipped README also records the npm integrity. |
| `750fb4420712486bb757aa7b72391b15` | MEDIUM | FIX | skill/README.md and the repository README pin npx skills@1.9.1. The shipped README also records the npm integrity. |
| `1303e5e7d63e40cab23290103645941e` | MEDIUM | MOVE | SECURITY.md stays outside skill/ and no longer uses a concrete privilege-helper example. |
| `77e5d49d245142249e95984e935041f7` | MEDIUM | FIX | skill/SKILL.md frontmatter sets allowed-tools. The Network section lists runtime endpoints and the human-approval gates. |
| `c00b7e01961e4a2fa4eb65df4880ebea` | MEDIUM | MOVE | Eval fixtures stay outside skill/. docker run now uses hello-world@sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa, a published index digest. |
| `6318fe26682d4f339991386fb54359f6` | MEDIUM | MOVE | Eval fixtures stay outside skill/. docker run now uses hello-world@sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa, a published index digest. |
| `f011e1b9a15949b885a96a0b9a739357` | MEDIUM | MOVE | Eval fixtures stay outside skill/. docker run now uses hello-world@sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa, a published index digest. |
| `ad28f2ac3f804e08980fca12ed7ff968` | MEDIUM | MOVE | Eval fixtures stay outside skill/. docker run now uses hello-world@sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa, a published index digest. |
| `3e3e7c8fb7da4835b0171d80c0ed06ae` | MEDIUM | MOVE | Eval fixtures stay outside skill/. docker run now uses hello-world@sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa, a published index digest. |
| `2aacc7dd01a74338bc25d62dbce8ebd1` | MEDIUM | FIX | vts-extract verify is read-only unless --yes is passed. preview_verification writes nothing. install still prints a plan and waits for --yes. |
| `bca372af464144f9b9a1e48ee8f6052d` | MEDIUM | MOVE | Those pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. Runtime endpoints are documented in skill/SKILL.md. |
| `136c6c883a0e4422aeaa0c752fc10fc6` | MEDIUM | MOVE | Those pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. Runtime endpoints are documented in skill/SKILL.md. |
| `af20901681c7439fafdfe8188cbdaac0` | MEDIUM | MOVE | Those pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. Runtime endpoints are documented in skill/SKILL.md. |
| `e91ee4c2bbbd47dc8ad14f8fbcae0e96` | MEDIUM | MOVE | Those pattern tests moved to crates/extractor/tests/safety_patterns.rs and still run under cargo test --locked. Runtime endpoints are documented in skill/SKILL.md. |
| `dec5849164534418926db7f6f8248ddd` | MEDIUM | FALSE POSITIVE | The eval harness string tells a human to run vts-extract verify. It does not run anything. The code is outside skill/. |
| `ab68c7b60a764ce6bbe10b831e229ff9` | MEDIUM | FIX | install/mod.rs now cites the .agents/skills layout instead of an unpinned installer command. |
| `d420f9e4f896456699680531718e5447` | MEDIUM | FIX | install/roots.rs now cites the .agents/skills layout instead of an unpinned installer command. |
| `08926d2e0e414775a6a5a71bd52081fa` | MEDIUM | FALSE POSITIVE | deps_probe.rs rejects an unverified yt-dlp binary. That is a defensive integrity test, and the file is outside skill/. |
| `ef327082c12947bcbc064013ece00655` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `a5922762b9f04d938c7895a4b2606eb1` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `eb42c3bb1b824ea984c95dc6ea2c7d5e` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `cfee3459aeb94eb0b36cb7b850d53d83` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `6509387f381e42b8bbbcc4e0ec9e0cbd` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `77e6b6c49b8848ab81f232ffeca6aa25` | MEDIUM | MOVE | dev_link tests stay outside skill/. They now expect the skill/ symlink target and npx skills@1.9.1. |
| `7a84eca88df54df29e4300ca86ffbca0` | MEDIUM | MOVE | install_plan.rs stays outside skill/. Its comment now cites the .agents/skills layout. |
| `4bcc8cab76564d90bb86856b866f388b` | MEDIUM | FIX | Removed the host-preference example from the sandbox rules. Host preference and persistence changes outside the throwaway workspace are prohibited. |
| `2dc3790908874fcda7572a1953699b53` | MEDIUM | FIX | The split checklist states that verify only reports until the user passes --yes, and install has its own approval. Quoted override strings are gone. |
| `ec1f815b8c9148a9b5833293f4792565` | MEDIUM | MOVE | scripts/dev-link.sh stays outside skill/. It links skill/ and prints npx skills@1.9.1. |
| `9d0ecaa4cfa142e6a0817ae1f57fff3a` | MEDIUM | MOVE | scripts/dev-link.sh stays outside skill/. It links skill/ and prints npx skills@1.9.1. |
| `609952be4b7a4590ad8de5f67a519c50` | MEDIUM | MOVE | scripts/dev-link.sh stays outside skill/. It links skill/ and prints npx skills@1.9.1. |
| `3c259ef07c664dbc997500f94a0e5a4b` | MEDIUM | MOVE | scripts/dev-link.sh stays outside skill/. It links skill/ and prints npx skills@1.9.1. |
| `faf0c45333ac4bc6a4212fdf7d5b381b` | MEDIUM | MOVE | scripts/dev-link.sh stays outside skill/. It links skill/ and prints npx skills@1.9.1. |

## Also done, not a separate finding

- Seatbelt and bubblewrap clear the child environment and pass only PATH, HOME, TMPDIR, TMP, LANG, LC_ALL, LC_CTYPE, TERM, and TZ.
- `vts-extract` 0.5.0 archive sha256 values are embedded in `skill/SKILL.md` and checked before the binary runs.
- Questions and the safer choices are in `docs/rebuild-questions.md`.
