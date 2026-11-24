# TakoPack 架构评审与设计决策

- 日期：2026-11-25
- 范围：`takopack-core` / `takopack-rust` / `takopack-python` / `takopack` / `xtask`
- 性质：设计原因记录 + 待执行方案，不是已完成的实现说明
- 结论：跨 crate 的职责分配已经基本合理，剩余问题主要在 crate 内部的模块粒度、少量跨层泄漏，以及同一个功能存在两套实现

## 1. 总体结论

当前分工：

| crate | 负责 |
|---|---|
| `takopack-core` | 公共数据契约 + 可选的共享 plumbing（network / tarball） |
| `takopack-rust` | Cargo 获取、解析、投影、resolution |
| `takopack-python` | PyPI 获取、校验、元数据富化、投影 |
| `takopack` | CLI + RPM 命名与渲染 |
| `xtask` | 开发期示例 / 回归工具 |

方向是对的。已经完成的调整：

- `Resolution` 从 core 移到 `takopack-rust`，由 `resolution` feature 控制；默认 `full` 包含它。
- `BuildRequirements` 从 CLI 移到 `rpm/dependencies.rs`。
- RPM 渲染层改为从 `takopack_core` 取类型，不再从 `takopack_rust` 的 re-export 取。
- 公共错误契约统一：core / rust / python 的错误实现 `Display + std::error::Error`，CLI 不再用 `{:?}` 输出错误。

## 2. 设计原则

1. **core 默认只做定义**：`default = []`；`network` / `tarball` 作为可选共享层保留；core 不引入 RPM 或前端专属语义。
2. **前端拥有获取、解析、富化**：Rust 管 Cargo，Python 管 PyPI；工作目录由调用方提供，库不在当前工作目录偷偷建临时目录。
3. **`takopack` 拥有 RPM 策略**：`Requires` / `BuildRequires` 的 relation 区分保留，但 capability 格式化尽量共用；渲染器不做文件 I/O。
4. **统一的 output 视图是中性的**：公共字段统一展示，Rust / Python 特有字段按 `Ecosystem` 条件展示；RPM capability 留给 spec 或显式模式。
5. **不变量由类型保证**：SemVer、单 package 这类约束前移到构造器 / 更窄的输出类型，renderer 只消费已验证的形态。
6. **能统一的统一，不能统一的不硬塞**：Rust / Python 的边界按语义划分，不为了“看起来统一”把 Cargo 概念塞进 Python，也不把 Python 的传输细节塞进 core。

## 3. 逐项决策

### 3.1 `takopack-python`

| 议题 | 设计原因 | 结论 / 后续动作 |
|---|---|---|
| `pypi/output.rs` 1119 行、6 类职责、1 个测试 | 还没来得及拆，后边再说 | 后续按 `metadata/`、`license.rs`、`url.rs`、`description.rs`、`output.rs` 拆分；`output.rs` 只留投影 |
| `PypiPackage` / `PypiInfo` / `PypiReleases` / `PypiReleaseFile` / `TempResource` 是 public | 历史可见性，没专门设计 | 收回 `pub(crate)`；公共面只保留 `PypiFetcher`、`Pypi`、`Output`（以及必要的错误类型） |
| `PypiFetcher.temp_root` 永远为 `None`，`tempdir_in(".")` 落在 CWD | 希望统一成调用方提供目录 | 对齐 Rust：CLI 建 `TempDir` 并传给 `PypiFetcher`；`Pypi` 只在给定目录下放 `source.archive` 和 `extract/` |
| `Pypi::extract()` public 且每次重新解压 | 实现细节，之前没有专门设计 | 私有化，并在 `Pypi` 内缓存解压结果；`output()` 不再重复解压 |
| `SpecMeta` 与 core 的 `PackageDescription` 字段重复 | 元数据富化需要可变字段，暂时保留 | 后续拆分 `metadata/` 时一起评估，是否复用 core 类型或改为更明确的本地元数据模型 |
| Python `Source0` 自己拼 `files.pythonhosted.org/...`，未使用 `SourceArtifact.url` | 架构设计问题，反映资源管理不统一 | 单独立项，统一设计 Source0 / 资源管理；不在本轮零散修改 |

### 3.2 `takopack-core`

| 议题 | 设计原因 | 结论 / 后续动作 |
|---|---|---|
| `default = ["network", "tarball"]` | core 应默认纯定义 | 改为 `default = []`；需要网络/解包的消费者显式开启 |
| `network` / `tarball` 留在 core | 有意作为可选共享层，避免为少量共享代码再加一个 crate | 保留，配合 `default = []` |
| `network::fetch_json` 无调用点 | 没有明确用途 | 删除 |
| `PackageBase.features` / `targets` 是 Rust 形状，Python 永远填空 | 当时划分有问题 | Rust / Python 侧要划分好；能统一的统一，不能统一的不硬塞。具体字段归属待设计 |
| `Dependency.lower_bound` 是 `Option<semver::Version>`，Python 暂不填依赖 | 先服务 Rust，Python 后续再抽象 | 暂不泛化；等 Python 真正需要表达依赖时再引入跨语言版本模型 |
| `Output` 允许 `Raw` 版本、多个 package | 想让 core 保持宽松 | 后续引入更窄的类型 / 构造器来保证不变量，renderer 不再 `expect` / `first()` |
| `core-reexport` 机制 | 刻意设计：下游只依赖一个前端库即可获得完整的 core 类型体验 | **不要删除或关闭该机制**。`Resolution` 移出 core 后，Rust 侧在 `resolution` feature 下原生 re-export，默认 `full` 包含，因此下游体验不变 |

### 3.3 `takopack-rust`

| 议题 | 设计原因 | 结论 / 后续动作 |
|---|---|---|
| `Process` 只提供 fetch → extract → parse 一条路 | 考虑到 RPM Spec 需要 `Source0`，刻意收束 | 保持收束，但在 crate 文档中写明：`Source0` 是上层打包策略，不是本 crate 的类型不变量；不新增 `parse_dir` 入口 |
| `pub mod cargo_dir`、`pub mod output`、`FromCratesIo::new(CrateInfo)` 等公共项 | 历史可见性，没专门设计 | 收窄到真正入口：`Process`、source traits/types、`Output`、`Resolution`；`cargo_dir` / `output` / `CrateInfo` 按需私有化或调整 re-export |
| `CargoDir::get_metadata` 无调用点，且泄漏 `cargo_metadata::{Metadata, CargoOpt}` | 历史 API | 优先删除或私有化；如果保留，需要明确它是公共 API 并补文档 |
| `Resolution` / `ResolvedDependency` / `UnsupportedDependency` | 已从 core 移入 `resolution` feature | 保持；默认由 `full` 开启，`Process::resolve` 同 feature 条件编译 |

### 3.4 `takopack` / RPM 层

| 议题 | 设计原因 | 结论 / 后续动作 |
|---|---|---|
| `rpm/dependencies.rs` 同时服务 `Requires`、`BuildRequires`、CLI 展示 | `Requires` 是库（源码存放），`BuildRequires` 是实际构建，目的不同，消费者多正常 | 保留 relation 区分；抽出共享 capability 层，统一 `crate(...)` / 版本后缀 / unsupported 文案，尽量复用 |
| `capability_suffix` 与 `calculate_compat_version` 重复 | 实现时顺手复制 | 删除重复，直接调用 `calculate_compat_version` |
| `registry.rs` 手写 `BASE_REQUIRES` / `source_line` / 对齐 | 迁移遗留 | 全面迁移到 `SpecWriter`；如需逐字节兼容旧格式，再给 `SpecWriter` 加“原样行”能力 |
| `cli/output.rs` legend 写死 Cargo、dependency 用 RPM capability | 希望跨生态统一，有架构美感 | 改为中性 canonical + `Ecosystem` 条件段；dependency 显示原生 requirement；RPM capability 留给 spec 或显式模式 |
| `rpm/python.rs::write` 做文件 I/O | 遗留 | 移回 CLI；渲染器只返回 `String` |
| `rpm/python.rs` 的 `Source0` 规则 | 资源管理架构问题 | 与 Python 目录所有权一起单独立项；当前先标注，不做零散修改 |
| `rpm/common.rs::package_summary` 只被 Rust renderer 使用 | 有意让 common 做共享工具 | 保留；如果后续语义继续分化，再按 renderer 拆分 |
| CLI 三套 `TempDir + Process`、两套 source 表示 | 只是还没统一 | 抽统一 load pipeline；`binary` 复用 `SourceCommand` / 统一 source 表示；`load()` 已返回 `&Output`，去掉重复 `output()` 调用 |
| `cli/source.rs` 的 `RustSourceError` 统一装箱 | 应该改成 typed enum | 改为 `CratesIo` / `Remote` / `Local` 三变体，保留错误分类并实现 `Display + Error + source()` |

### 3.5 `xtask`

| 议题 | 设计原因 | 结论 / 后续动作 |
|---|---|---|
| 当前只跑 `rust binary`，diff 非空不失败 | 它应该是各语言 spec 的 e2e 回归，不管 output | 扩展为覆盖 `rust spec` / `rust binary` / `python spec`；diff 非空应失败；`output` 不纳入 |
| examples 使用远程 URL | e2e 需要稳定性 | 改为固定 fixture（本地归档或带 checksum 的固定 URL），避免网络和上游 tag 变化导致假失败 |

## 4. 建议执行顺序

以下顺序是建议，不代表已经开工。

### Phase 1：低风险收口

- core `default = []`，删 `fetch_json`
- 收窄 `takopack-rust` 公共可见性
- 收窄 Python DTO 可见性
- `rpm/python.rs::write` 移回 CLI
- CLI 统一 `load()` / source
- `RustSourceError` 改 typed enum

### Phase 2：格式化与视图

- `registry.rs` 迁移到 `SpecWriter`
- `cli/output.rs` 改中性 canonical + `Ecosystem` 条件段
- `rpm/dependencies.rs` 按 capability / relation 分层，统一 unsupported 文案

### Phase 3：结构与不变量

- 拆 `takopack-python/src/pypi/output.rs`
- 引入不变量类型（Rust SemVer、Python 单 package）

### Phase 4：架构

- `Source0` / 资源管理统一设计
- Python 目录所有权改为调用方提供（对齐 Rust）

### Phase 5：回归

- `xtask` 扩展成各语言 spec 的 e2e
- 使用固定 fixture，diff 非空失败

## 5. 未决与风险

1. **Source0 / 资源管理**：这是目前最大的架构未决项。至少涉及：Python 临时目录所有权、PyPI 规范源 URL、Rust local archive 没有 URL 时如何表达 Source0、以及 spec 渲染应使用哪一份 URL。
2. **core 类型学**：`PackageBase` 的通用字段、`Dependency.lower_bound` 的 SemVer 绑定、`Ecosystem` / `DependencySource` 的封闭 enum，都需要在“先服务 Rust”与“未来多语言”之间再做一次设计。
3. **不变量类型**：Rust 的 SemVer、Python 的单 package 如果只用约定保证，renderer 会长期保留 `expect` / `first()`；需要决定是引入 `RustOutput` / `PythonOutput` 还是给 `Output` 加构造函数。
4. **xtask 稳定性**：远程 URL 不适合作为 e2e 的唯一样本源；需要 fixture 策略，否则回归结果不可信。
5. **`core-reexport`**：是刻意保留的“一库完整体验”设计，不应在收窄公共 API 时误删。

## 6. 当前状态快照（截至记录时）

- `cargo check --workspace --all-targets`：通过
- `cargo test --workspace`：66 个测试全过
  - `takopack` 13 / `takopack-core` 7 / `takopack-python` 3 / `takopack-rust` 43
- `cargo fmt --all -- --check`：通过
- `cargo doc --workspace --no-deps`：无 warning
- clippy 剩余为既有风格项（`collapsible_if`、`needless_borrow` 等），与 error 相关的诊断已清理
- 本轮只做评审和记录，没有改代码
