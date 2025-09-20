```shell
$ cargo leptos new --git git@github.com:zhangningboo/start-axum-workspace.git
$ cd start-axum-workspace
$ cargo leptos watch
```
## tailwindcss
- tailwindcss v4.1.13 20250912
```shell
$ npm install tailwindcss @tailwindcss/cli
$ npm view tailwindcss version
$ npm view @tailwindcss/cli version
$ npx tailwindcss -o style/tailwindv4.1.13.css
# with node(不推荐了)
$ vim style/index.css
# @import "tailwindcss";
$ npx @tailwindcss/cli -i style/index.scss -o style/main.scss --watch  # 实时监测项目中的css改动，实时更新需要的css
```