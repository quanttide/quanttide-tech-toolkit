"""咨询解决方案契约（ConsultSolution）——量潮咨询「一个方案一篇文档」的形状。

事实源：provider 桶里的 ``<prefix>/solution/<name>.json``，由 qtcloud-consult 读、
Lite / Site / Studio 渲染。正文固定四段：需求、意图、方案、验收。
"""

from __future__ import annotations

import re
from collections.abc import Mapping
from dataclasses import dataclass

# 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key
_TASK_ITEM = re.compile(r"^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$")


@dataclass(frozen=True)
class ConsultSolution:
    """一个咨询解决方案：标识、标题、一句话描述与 markdown 正文。"""

    #: 标识，如 ``ai-coding``；认领记录按它关联。
    name: str
    #: 标题，如 ``AI 编程``。
    title: str
    #: 一句话描述，列表与首屏引用用。
    description: str
    #: markdown 正文：需求、意图、方案、验收四段。
    content: str

    @classmethod
    def from_dict(cls, row: Mapping[str, object]) -> ConsultSolution:
        """从 provider 下发的 JSON 解析。"""
        return cls(
            name=str(row.get("name") or ""),
            title=str(row.get("title") or ""),
            description=str(row.get("description") or ""),
            content=str(row.get("content") or ""),
        )

    @property
    def is_valid(self) -> bool:
        """必填字段是否齐备：name / title / content。"""
        return bool(self.name and self.title and self.content)

    def validate(self) -> None:
        """必填字段缺一个就抛 ``ValueError``。"""
        if not self.name:
            raise ValueError("name is required")
        if not self.title:
            raise ValueError("title is required")
        if not self.content:
            raise ValueError("content is required")

    @property
    def criteria(self) -> list[str]:
        """验收标准原文，顺序与正文一致。"""
        return criteria_of(self.content)


def criteria_of(content: str) -> list[str]:
    """从正文里取出验收标准原文，顺序与正文一致。

    验收标准不单独存字段——它住在正文「验收」段的任务列表条目里（``- [ ] 原文``），
    所以标准改了原文，按旧原文落下的判定不再计数。
    """
    out: list[str] = []
    for line in content.splitlines():
        match = _TASK_ITEM.match(line)
        if match:
            out.append(match.group(1))
    return out
