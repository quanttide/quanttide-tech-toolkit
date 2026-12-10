/// 咨询解决方案契约（ConsultSolution）——量潮咨询「一个方案一篇文档」的形状。
///
/// 事实源：provider 桶里的 `<prefix>/solution/<name>.json`，由 qtcloud-consult 读、
/// Lite / Site / Studio 渲染。正文固定四段：需求、意图、方案、验收。
library;

/// 一个咨询解决方案：标识、标题、一句话描述与 markdown 正文。
class ConsultSolution {
  /// 构造一份契约。
  const ConsultSolution({
    required this.name,
    required this.title,
    required this.description,
    required this.content,
  });

  /// 从 provider 下发的 JSON 解析。
  factory ConsultSolution.fromJson(Map<String, dynamic> json) => ConsultSolution(
        name: '${json['name'] ?? ''}',
        title: '${json['title'] ?? ''}',
        description: '${json['description'] ?? ''}',
        content: '${json['content'] ?? ''}',
      );

  /// 标识，如 `ai-coding`；认领记录按它关联。
  final String name;

  /// 标题，如 `AI 编程`。
  final String title;

  /// 一句话描述，列表与首屏引用用。
  final String description;

  /// markdown 正文：需求、意图、方案、验收四段。
  final String content;

  /// 必填字段是否齐备：name / title / content。
  bool get isValid => name.isNotEmpty && title.isNotEmpty && content.isNotEmpty;

  /// 验收标准原文，顺序与正文一致。
  List<String> get criteria => criteriaOf(content);
}

/// 正文里的任务列表条目：一条一个验收标准，判定记录按原文落 key。
final RegExp _taskItem = RegExp(r'^\s*[-*+]\s+\[[ xX]\]\s+(.+?)[ \t]*$', multiLine: true);

/// 从正文里取出验收标准原文，顺序与正文一致。
///
/// 验收标准不单独存字段——它住在正文「验收」段的任务列表条目里（`- [ ] 原文`），
/// 所以标准改了原文，按旧原文落下的判定不再计数。
List<String> criteriaOf(String content) => [
      for (final match in _taskItem.allMatches(content)) match.group(1)!,
    ];
