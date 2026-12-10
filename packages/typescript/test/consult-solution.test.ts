import { describe, expect, it } from 'vitest';
import { criteriaOf, isConsultSolution } from '../src/index.js';

describe('ConsultSolution', () => {
  it('字段齐备才认作契约（name / title / content 必填）', () => {
    expect(
      isConsultSolution({ name: 'ai-coding', title: 'AI 编程', description: '', content: '## 验收\n' }),
    ).toBe(true);
    expect(isConsultSolution({ name: '', title: 'AI 编程', content: '## 验收\n' })).toBe(false);
    expect(isConsultSolution({ name: 'ai-coding', content: '## 验收\n' })).toBe(false);
    expect(isConsultSolution({ name: 'ai-coding', title: 'AI 编程', content: '' })).toBe(false);
    expect(isConsultSolution(null)).toBe(false);
  });

  it('验收标准取正文里的任务列表条目原文，顺序与正文一致', () => {
    const content = [
      '## 需求',
      '',
      '新员工要能接手代码。',
      '',
      '## 验收',
      '',
      '- [ ] 读得到有权限的仓库。',
      '- [x] 改动落在本人分支。',
      '  - [ ] 换人能跑通。',
      '- 普通列表项不算标准。',
    ].join('\n');

    expect(criteriaOf(content)).toEqual([
      '读得到有权限的仓库。',
      '改动落在本人分支。',
      '换人能跑通。',
    ]);
    expect(criteriaOf('## 验收\n\n（暂无）\n')).toEqual([]);
  });
});
