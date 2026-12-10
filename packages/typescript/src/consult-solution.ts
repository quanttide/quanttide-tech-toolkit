/**
 * 咨询解决方案契约（ConsultSolution）——量潮咨询「一个方案一篇文档」的形状。
 *
 * 事实源：provider 桶里的 `<prefix>/solution/<name>.json`，由 qtcloud-consult 读、
 * Lite / Site / Studio 渲染。正文固定四段：需求、意图、方案、验收。
 */

/** 一个咨询解决方案：标识、标题、一句话描述与 markdown 正文。 */
export interface ConsultSolution {
  /** 标识，如 ai-coding；认领记录按它关联。 */
  name: string;
  /** 标题，如 AI 编程。 */
  title: string;
  /** 一句话描述，列表与首屏引用用。 */
  description: string;
  /** markdown 正文：需求、意图、方案、验收四段。 */
  content: string;
}

// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key
const TASK_ITEM = /^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$/;

/**
 * 从正文里取出验收标准原文，顺序与正文一致。
 *
 * 验收标准不单独存字段——它住在正文「验收」段的任务列表条目里（`- [ ] 原文`），
 * 所以标准改了原文，按旧原文落下的判定不再计数。
 */
export function criteriaOf(content: string): string[] {
  const out: string[] = [];
  for (const line of content.split('\n')) {
    const match = TASK_ITEM.exec(line);
    if (match) out.push(match[1]);
  }
  return out;
}

/** 必填字段：name / title / content；缺一个就不是一份契约。 */
export function isConsultSolution(value: unknown): value is ConsultSolution {
  if (typeof value !== 'object' || value === null) return false;
  const row = value as Record<string, unknown>;
  return (
    typeof row.name === 'string' &&
    row.name !== '' &&
    typeof row.title === 'string' &&
    row.title !== '' &&
    typeof row.content === 'string' &&
    row.content !== ''
  );
}
