# quanttide-tech（TypeScript）

量潮技术标准库——跨业务、跨领域流程整合。

## 模型

### ConsultSolution（咨询解决方案契约）

量潮咨询「一个方案一篇文档」的形状：`name`（标识）、`title`、`description`、`content`（markdown 正文）。
正文固定四段：需求、意图、方案、验收；验收标准写在正文「验收」段的任务列表条目里（`- [ ] 原文`），
**不单独存字段**——判定记录按标准原文落 key，标准改了原文旧判定不再计数。
必填字段：`name` / `title` / `content`。

```ts
import { criteriaOf, isConsultSolution, type ConsultSolution } from 'quanttide-tech';

const solution: ConsultSolution = { name: 'ai-coding', title: 'AI 编程', description: '一句话', content };
isConsultSolution(solution); // 必填字段校验
criteriaOf(solution.content); // 验收标准原文
```

## 开发

```bash
npm install
npm test
npm run build
```
