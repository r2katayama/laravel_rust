use std::process::ExitCode;

// サーバで多発する、スレッドをまたぐ小さく短命なアロケーションは、システムのアロケータより mimalloc の方が速い...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure().run()
}
