# First run

[中文](#中文) · [Try in browser](https://wnzai.github.io/magpie-rust/#live-demo) · [Stable downloads](https://github.com/wnzai/magpie-rust/releases/latest)

Explore the **simulated** routing demo before connecting your own provider. The phone app controls a paired computer. It cannot host the gateway.

**Mac arm64 DMG · Windows x64 MSI/EXE · Linux x64 DEB/AppImage · CLI tar.gz/ZIP**

Compare the download with the same release’s SHA256SUMS.txt before opening. A match checks file integrity only. macOS builds lack Apple notarization. Windows builds lack Authenticode signatures. Gatekeeper, Smart App Control or admin policy may block launch. Keep protections enabled. If blocked, use the browser link above or ask your administrator.

Close your clients first. Run `magpie-rust setup` with your provider, then `magpie-rust doctor` and `magpie-rust quota`. For a local test with no keys, use the script below. It checks routing to a loopback server and byte-for-byte restoration of a temporary Codex config. To undo real client wiring, close clients, run `magpie-rust disconnect all` and then `magpie-rust down`. Keep backups if you edited files since connecting.

## 中文

[免安装体验](https://wnzai.github.io/magpie-rust/#live-demo) · [正式版下载](https://github.com/wnzai/magpie-rust/releases/latest)

先在网页模拟限流切换。真实接入需要自己的上游。Android 是已配对电脑的遥控器，网关运行在电脑上。

**Mac arm64 DMG · Windows x64 MSI/EXE · Linux x64 DEB/AppImage · CLI tar.gz/ZIP**

打开前对照同版本 SHA256SUMS.txt 核对文件。校验一致只能说明文件匹配，不能证明发布者身份。macOS 未经 Apple 公证，Windows 无 Authenticode 签名。系统或公司策略可能阻止启动，请保留安全防护，改用网页体验或联系管理员。

关闭客户端，用自己的服务商运行 `magpie-rust setup`，再用 `magpie-rust doctor` 排错、`magpie-rust quota` 查看用量。下方自测无需密钥，会转发本机测试请求并逐字节比对临时 Codex 配置。要撤销真实接入，先另存接入后的手改内容，关闭客户端，再运行 `magpie-rust disconnect all` 和 `magpie-rust down`。

## SHA-256

Replace FILE with the downloaded file path / 将 FILE 替换为下载文件路径。

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath "FILE"
```

```sh
shasum -a 256 "FILE"  # macOS
sha256sum "FILE"     # Linux
```

## Local test / 本地自测

From a source checkout with Python 3 and the installed CLI on PATH. Run from the repository root. Look for PASS.

在源码仓库根目录运行，需 Python 3、已加入 PATH 的命令行工具。看到 PASS 即通过。

```sh
python3 scripts/first-run.py
```

```powershell
py -3 scripts/first-run.py
```

[Apple Gatekeeper](https://support.apple.com/102445) · [Windows Smart App Control](https://support.microsoft.com/en-gb/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) · [All projects](https://github.com/wnzai)
