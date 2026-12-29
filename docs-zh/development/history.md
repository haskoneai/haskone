# 仓库历史与合并 Argus

haskone 的公开历史从一个提交开始，该提交包含项目在 2026-12-29 时的全部文件。此前的历史（从 Argus 的第一个提交，到 haskone 合并 Argus 0.9.2 以及派生后的自有工作）不在公开仓库中：

- Argus 自身的历史在其仓库 [github.com/Ray-lea/Argus](https://github.com/Ray-lea/Argus)。
- 维护者的克隆在本地分支 `archive/full-history` 中保留完整历史，该分支从不推送。

致谢与许可声明不依赖历史：它们写在 `README.md`、`LICENSE`、`THIRD-PARTY-NOTICES.txt`、`changelog/argus/` 与应用的“关于”页中。

## 在本地查看完整历史

本地替换把公开的起始提交接到存档的历史上，使 `git log`、`git blame` 与合并都能看到全部历史：

```bash
git replace --graft <起始提交> archive/full-history
```

替换引用只留在本克隆中：`git push` 不发送它们，推送也不会发送存档的提交。为稳妥起见，推送时设置 `GIT_NO_REPLACE_OBJECTS=1`。

## 合并新版 Argus

以 Argus 为父提交的合并提交会再次推送 Argus 的全部历史。因此每个 Argus 版本都以一个普通提交引入：

1. 获取 Argus：`git fetch upstream`（其标签放在 `argus/` 下，见[haskone 自己的版本号](release.md#haskone-自己的版本号)）。
2. 在上述替换已设置的情况下运行 `git merge --squash argus/vX.Y.Z`，Git 会经由存档的历史找到共同基点。
3. 解决冲突后提交，说明可写作 `chore: merge Argus X.Y.Z`。该提交只有一个父提交，推送时只发送它。
4. 用 Argus 的文件替换 `changelog/argus/` 中的文件，并在更新日志条目中写明 Argus 版本。

在下表记录最近合并的 Argus 版本，下次合并时从这里开始。

| 最近合并的 Argus 版本 | Argus 提交 |
| --- | --- |
| 0.9.2 | `44461ebd`（`chore(release): v0.9.2`） |
