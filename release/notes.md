# v0.2.4

- 将 serde_json 升级到 1.0.157，修复 JSON 反序列化相关的安全问题
- 更新 DOMPurify、Vite、pnpm 和前端检查工具的依赖，修复安全审计发现的问题
- 适用于 CPR 3.70.0 的 RPC v9 和 middleware v7
- 定向检测请同时升级「账号请求头检测」至 v0.1.3，原有覆写规则和出站绑定保存在原实例中

## 升级须知

CPR 3.69.0 请继续使用 [v0.2.2](https://github.com/SilentFlower/cpr-account-headers/releases/tag/v0.2.2)。按照[宿主升级说明](https://github.com/zyycn/codex-proxy-rs/releases/tag/v3.70.0)备份并停流升级。随后在原实例切换至本版，确认运行状态、设置及绑定再恢复流量

安装包面向 Linux x86_64，要求 glibc 2.34 或更高版本
