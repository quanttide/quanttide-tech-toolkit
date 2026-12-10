
//! 咨询解决方案契约（ConsultSolution）——量潮咨询「一个方案一篇文档」的形状。
//!
//! 事实源：provider 桶里的 `<prefix>/solution/<name>.json`，由 qtcloud-consult 读、
//! Lite / Site / Studio 渲染。正文固定四段：需求、意图、方案、验收。

/// 一个咨询解决方案：标识、标题、一句话描述与 markdown 正文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsultSolution {
    /// 标识，如 `ai-coding`；认领记录按它关联。
    pub name: String,
    /// 标题，如 `AI 编程`。
    pub title: String,
    /// 一句话描述，列表与首屏引用用。
    pub description: String,
    /// markdown 正文：需求、意图、方案、验收四段。
    pub content: String,
}

impl ConsultSolution {
    /// 构造一份契约。
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: description.into(),
            content: content.into(),
        }
    }

    /// 必填字段是否齐备：name / title / content。
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.name.is_empty() {
            return Err("name is required");
        }
        if self.title.is_empty() {
            return Err("title is required");
        }
        if self.content.is_empty() {
            return Err("content is required");
        }
        Ok(())
    }

    /// 验收标准原文，顺序与正文一致。
    pub fn criteria(&self) -> Vec<&str> {
        criteria(&self.content)
    }
}

/// 从正文里取出验收标准原文，顺序与正文一致。
///
/// 验收标准不单独存字段——它住在正文「验收」段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
pub fn criteria(content: &str) -> Vec<&str> {
    content
        .lines()
        .filter_map(|line| {
            let bullet = line
                .trim_start()
                .strip_prefix("- ")
                .or_else(|| line.trim_start().strip_prefix("* "))
                .or_else(|| line.trim_start().strip_prefix("+ "))?;
            let text = bullet
                .strip_prefix("[ ] ")
                .or_else(|| bullet.strip_prefix("[x] "))
                .or_else(|| bullet.strip_prefix("[X] "))?
                .trim_end();
            (!text.is_empty()).then_some(text)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_requires_name_title_content() {
        let full = ConsultSolution::new("ai-coding", "AI 编程", "", "## 验收\n");
        assert_eq!(full.validate(), Ok(()));
        assert_eq!(
            ConsultSolution::new("", "AI 编程", "", "## 验收\n").validate(),
            Err("name is required")
        );
        assert_eq!(
            ConsultSolution::new("ai-coding", "", "", "## 验收\n").validate(),
            Err("title is required")
        );
        assert_eq!(
            ConsultSolution::new("ai-coding", "AI 编程", "", "").validate(),
            Err("content is required")
        );
    }

    #[test]
    fn criteria_takes_task_items_only() {
        let content = "## 需求\n\n新员工要能接手代码。\n\n## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n";
        let solution = ConsultSolution::new("ai-coding", "AI 编程", "", content);

        assert_eq!(
            solution.criteria(),
            vec!["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
        );
        assert!(criteria("## 验收\n\n（暂无）\n").is_empty());
    }
}
