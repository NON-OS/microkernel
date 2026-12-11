# `trusted_path_poc`: runnable witnesses for the trusted-path fixes

Each module mirrors one decision the kernel makes on the trusted path, and
the tests under `tests/` assert the outcome the fix guarantees. They run
beside the Lean theorems that prove the same rules:

| Module | Kernel decision | Lean theorem module |
|---|---|---|
| `input_authority.rs` | posting input needs `InputSource`, draining it `InputConsumer` | [`InputConsumer`](../lean/Nonos/InputConsumer.lean) |
| `reply_correlation.rs` | a reply is delivered only for its own nonzero call token | [`ReplyCorrelation`](../lean/Nonos/ReplyCorrelation.lean) |
| `frame_alloc.rs` | no frame is handed out twice: exhaustion returns none, no fallback | [`FrameNoAlias`](../lean/Nonos/FrameNoAlias.lean) |
| `register_auth.rs` | registering a service needs `RegisterService`, with no low-pid shortcut | [`ServiceRegisterAuth`](../lean/Nonos/ServiceRegisterAuth.lean) |
| `framebuffer.rs` | the present blit swaps red and blue once on RGB firmware | [`FramebufferSwap`](../lean/Nonos/FramebufferSwap.lean) |

The comment of each module names the kernel file it mirrors. The crate is
standalone, its own workspace root, with no dependencies:

```
cd verification/trusted_path_poc && cargo test
```
