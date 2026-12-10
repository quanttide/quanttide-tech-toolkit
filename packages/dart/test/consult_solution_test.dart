import 'package:quanttide_tech/quanttide_tech.dart';
import 'package:test/test.dart';

const _content = '## 需求\n\n新员工要能接手代码。\n\n## 验收\n\n'
    '- [ ] 读得到有权限的仓库。\n'
    '- [x] 改动落在本人分支。\n'
    '  - [ ] 换人能跑通。\n'
    '- 普通列表项不算标准。\n';

void main() {
  test('必填字段齐备才认作契约', () {
    const full = ConsultSolution(
      name: 'ai-coding',
      title: 'AI 编程',
      description: '',
      content: _content,
    );
    expect(full.isValid, isTrue);
    expect(
      const ConsultSolution(name: '', title: 'AI 编程', description: '', content: _content).isValid,
      isFalse,
    );
    expect(
      const ConsultSolution(name: 'ai-coding', title: '', description: '', content: _content).isValid,
      isFalse,
    );
    expect(
      const ConsultSolution(name: 'ai-coding', title: 'AI 编程', description: '', content: '').isValid,
      isFalse,
    );
  });

  test('验收标准取正文里的任务列表条目原文，顺序与正文一致', () {
    expect(criteriaOf(_content), ['读得到有权限的仓库。', '改动落在本人分支。', '换人能跑通。']);
    expect(criteriaOf('## 验收\n\n（暂无）\n'), isEmpty);
  });

  test('从 provider 下发的 JSON 解析', () {
    final solution = ConsultSolution.fromJson({
      'name': 'ai-coding',
      'title': 'AI 编程',
      'description': '一句话',
      'content': _content,
    });
    expect(solution.name, 'ai-coding');
    expect(solution.description, '一句话');
    expect(solution.criteria, hasLength(3));
  });
}
