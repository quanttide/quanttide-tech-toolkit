package quanttide

import (
	"fmt"
	"regexp"
	"strings"
)

// ConsultSolution 是咨询解决方案契约：一个方案一篇文档。
//
// 事实源：provider 桶里的 <prefix>/solution/<name>.json，由 qtcloud-consult 读、
// Lite / Site / Studio 渲染。正文固定四段：需求、意图、方案、验收。
type ConsultSolution struct {
	// Name 标识，如 ai-coding；认领记录按它关联。
	Name string `json:"name"`
	// Title 标题，如 AI 编程。
	Title string `json:"title"`
	// Description 一句话描述，列表与首屏引用用。
	Description string `json:"description"`
	// Content markdown 正文：需求、意图、方案、验收四段。
	Content string `json:"content"`
}

// taskItem 匹配正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
var taskItem = regexp.MustCompile(`^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$`)

// Criteria 从正文里取出验收标准原文，顺序与正文一致。
//
// 验收标准不单独存字段——它住在正文「验收」段的任务列表条目里（- [ ] 原文），
// 所以标准改了原文，按旧原文落下的判定不再计数。
func Criteria(content string) []string {
	out := []string{}
	for _, line := range strings.Split(content, "\n") {
		if match := taskItem.FindStringSubmatch(line); match != nil {
			out = append(out, match[1])
		}
	}
	return out
}

// Criteria 返回本方案的验收标准原文。
func (s ConsultSolution) Criteria() []string { return Criteria(s.Content) }

// Validate 检查必填字段：name / title / content 缺一个就不是一份契约。
func (s ConsultSolution) Validate() error {
	if s.Name == "" {
		return fmt.Errorf("name is required")
	}
	if s.Title == "" {
		return fmt.Errorf("title is required")
	}
	if s.Content == "" {
		return fmt.Errorf("content is required")
	}
	return nil
}
