## SAT

- Download LLVM
https://gh-proxy.com/https://github.com/llvm/llvm-project/releases/download/llvmorg-21.1.3/LLVM-21.1.3-win32.exe


```sh
rustup target add i686-pc-windows-msvc
rustup default stable-i686-pc-windows-msvc

# rustup default stable-x86_64-pc-windows-msvc
rustup show

# Build the library and the executable for debug
// build crypto32.dll
cargo build --lib
// build svchost.exe
cargo build

# Build the library and the executable for release
cargo build --release --lib
cargo build --release
```

---------------------------------------------


1. 注入器打开之前必须关闭Bluebook.exe
2. win11必须开启wmic
3. 注册表：

HKEY_CURRENT_USER/App
- DEV  值：0/1 类型： REG_SZ(字符串值) 默认：0， 是否走 dev 模式，dev 模式会注入frida_agent.dll,非 dev 模式注入自己的DLL
- LOG  值：0/1 类型： REG_SZ(字符串值) 默认：0， 是否开启LOG以及文件日志输出("C:\Users\Administrator\app.log")
- DLL  值：0/1 类型： REG_SZ(字符串值) 默认：0， 是否开启DLL的调试
- UID  类型： REG_SZ(字符串值)， uuid md5 缓存 注入器自动生成 手动修改无效


# 建议

- 打包发布时用 cargo build --release --lib 和 cargo build --release
- 生产环境 删除 C:\Users\Administrator\app.log ， HKEY_CURRENT_USER/App/DEV， HKEY_CURRENT_USER/App/LOG， HKEY_CURRENT_USER/App/DLL