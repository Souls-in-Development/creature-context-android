# Android platform matrix

| Capability | State | Evidence boundary |
| --- | --- | --- |
| Deterministic Rust core | Host-testable | CI exercises the portable core |
| Rust AICore adapter fallback | Host-testable | Reports unavailable without a linked bridge |
| Kotlin AICore client | Incomplete | Client binding contains a `TODO`; not compiled or run here |
| JNI bridge | Missing | Required exports are documented but not implemented |
| Live Gemini Nano inference | Unverified | Requires supported Android hardware and SDK |
| Android watcher | Unavailable | No Android-native watcher is claimed |
| Resident service | Unavailable | No Android supervisor adapter is present |
| Native metadata projection | Unavailable | No writer is implemented |
