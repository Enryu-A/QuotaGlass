import { execFileSync } from 'node:child_process';

const date = new Intl.DateTimeFormat('sv-SE', { timeZone: 'Asia/Shanghai' }).format(new Date());
const [year, month, day] = date.split('-');
const prefix = `v${year}.${month}${day}.`;
const tags = execFileSync('git', ['ls-remote', '--refs', '--tags', 'origin', `refs/tags/${prefix}*`], { encoding: 'utf8' });
let last = 0;
for (const row of tags.trim().split('\n')) {
  const number = row.split(`refs/tags/${prefix}`)[1];
  if (/^[1-9]\d*$/.test(number)) last = Math.max(last, Number(number));
}

const next = prefix + (last + 1);
const [candidate, extra] = process.argv.slice(2);
if (extra !== undefined || (candidate !== undefined && candidate !== next)) {
  console.error(`版本号不符合发布规则。北京时间 ${date} 的下一个标签应为 ${next}`);
  process.exitCode = 1;
} else {
  console.log(next);
}
