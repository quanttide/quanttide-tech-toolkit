import quanttide_tech
from quanttide_tech import ConsultSolution, criteria_of

CONTENT = (
    "## 需求\n\n新员工要能接手代码。\n\n## 验收\n\n"
    "- [ ] 读得到有权限的仓库。\n"
    "- [x] 改动落在本人分支。\n"
    "  - [ ] 换人能跑通。\n"
    "- 普通列表项不算标准。\n"
)


def test_validate_requires_name_title_content():
    ConsultSolution("ai-coding", "AI 编程", "", CONTENT).validate()
    assert ConsultSolution("ai-coding", "AI 编程", "", CONTENT).is_valid

    for broken, message in (
        (ConsultSolution("", "AI 编程", "", CONTENT), "name is required"),
        (ConsultSolution("ai-coding", "", "", CONTENT), "title is required"),
        (ConsultSolution("ai-coding", "AI 编程", "", ""), "content is required"),
    ):
        try:
            broken.validate()
        except ValueError as err:
            assert str(err) == message
        else:
            raise AssertionError(f"缺字段应报错：{message}")


def test_criteria_takes_task_items_only():
    assert criteria_of(CONTENT) == ["读得到有权限的仓库。", "改动落在本人分支。", "换人能跑通。"]
    assert ConsultSolution("ai-coding", "AI 编程", "", CONTENT).criteria == criteria_of(CONTENT)
    assert criteria_of("## 验收\n\n（暂无）\n") == []


def test_from_dict():
    solution = ConsultSolution.from_dict(
        {"name": "ai-coding", "title": "AI 编程", "description": "一句话", "content": CONTENT}
    )
    assert solution.name == "ai-coding"
    assert solution.description == "一句话"
    assert quanttide_tech.__version__ == "0.1.0"
