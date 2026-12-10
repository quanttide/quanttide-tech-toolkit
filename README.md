# 量潮科技标准库

应用层标准库——跨业务、跨领域流程整合。

> 本仓库由 ROADMAP 预留项转为实体仓库（2026-08-10 创建），定位见元仓库 quanttide-toolkit 的 [README](https://github.com/quanttide/quanttide-toolkit/blob/main/README.md)。

## 包清单

| 语言 | 路径 | 说明 |
|------|------|------|
| Python | [`packages/python`](packages/python) | Python 包 `quanttide-tech`，uv + hatchling，src 布局 |
| Rust | [`packages/rust`](packages/rust) | Rust crate `quanttide-tech`，Cargo 标准布局 |
| Dart | [`packages/dart`](packages/dart) | Dart SDK `quanttide_tech`，`lib/` + `test/` 布局 |
| Go | [`packages/go`](packages/go) | Go 子目录模块，`pkg/` 布局 |
| TypeScript | [`packages/typescript`](packages/typescript) | npm 包 `quanttide-tech`，tsc + vitest，ESM |

各语言包独立演进，共用仓库版本号各自管理（见各自 CHANGELOG）。

## 模型

跨语言共用的数据契约，各语言包同名实现（字段与方法一致，取该语言惯用写法）：

| 模型 | 含义 | 字段 |
|------|------|------|
| `ConsultSolution` | 咨询解决方案契约——一个方案一篇文档 | `name`（标识）/ `title` / `description` / `content`（markdown，正文四段：需求、意图、方案、验收） |

`ConsultSolution` 的验收标准不单独存字段：正文「验收」段的任务列表条目（`- [ ] 原文`）就是标准，
判定记录按原文落 key——标准改了原文，旧判定不再计数。各语言包都提供必填校验与标准提取。

## 发布

| 包 | 发布方式 | 标识 |
|----|---------|------|
| TypeScript | 推 tag → `publish-typescript` 工作流发布 npm（`quanttide-tech`），发完轮询 tarball 可下载 | `typescript/vX.Y.Z` |
| Go | 推 tag 即可被 `go get` 取到（子目录模块，tag 带全路径前缀） | `packages/go/vX.Y.Z` |
| Dart / Rust / Python | 暂未发到 pub.dev / crates.io / PyPI；使用方走 git / 路径依赖 | — |
