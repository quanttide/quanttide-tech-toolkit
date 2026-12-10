package quanttide

import "testing"

func TestConsultSolutionValidate(t *testing.T) {
	full := ConsultSolution{Name: "ai-coding", Title: "AI 编程", Content: "## 验收\n"}

	if err := full.Validate(); err != nil {
		t.Errorf("字段齐备时不该报错，实际 %v", err)
	}

	cases := map[string]ConsultSolution{
		"name is required":    {Title: "AI 编程", Content: "## 验收\n"},
		"title is required":   {Name: "ai-coding", Content: "## 验收\n"},
		"content is required": {Name: "ai-coding", Title: "AI 编程"},
	}
	for want, broken := range cases {
		err := broken.Validate()
		if err == nil || err.Error() != want {
			t.Errorf("Validate() = %v，want %q", err, want)
		}
	}
}

func TestConsultSolutionCriteria(t *testing.T) {
	solution := ConsultSolution{
		Name:    "ai-coding",
		Title:   "AI 编程",
		Content: "## 需求\n\n新员工要能接手代码。\n\n## 验收\n\n- [ ] 读得到有权限的仓库。\n- [x] 改动落在本人分支。\n  - [ ] 换人能跑通。\n- 普通列表项不算标准。\n",
	}

	want := []string{"读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"}
	got := solution.Criteria()
	if len(got) != len(want) {
		t.Fatalf("Criteria() = %v，want %v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("Criteria() = %v，want %v", got, want)
		}
	}

	if empty := Criteria("## 验收\n\n（暂无）\n"); len(empty) != 0 {
		t.Errorf("正文没有任务列表条目时应为空，实际 %v", empty)
	}
}
