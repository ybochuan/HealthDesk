# Release 隔离启动诊断候选

基于 PR #23 head 45dccf89a99db6b24664862816da1299ca13f3a3，未修改该 PR。第二轮 [Windows](https://github.com/ybochuan/HealthDesk/actions/runs/52472956444) 57m36s，四路绿；[Android](https://github.com/ybochuan/HealthDesk/actions/runs/52472956440) 11/11绿。Release 676通过/6忽略，bin57/57，实际链接、DirectML正规化、OCR与pre-smoke provenance成功；合并事件实际 e7b4694 tree 49cad3d0 与冻结候选一致。最后80秒 CDP 未就绪，应用未报告退出；**不能从此证明根因或已启动**。全部 npm 与四路 Cargo download cache miss，whole workflow hash改变导致精确键变化；不启用编译产物缓存、不改现有键，待全绿后分别实测温缓存和复核稳定下载缓存键。

本候选只修改 smoke.cjs：正向启动探针80s/最多160轮、单探针最多1s，原生退出/信号/spawn error/超时一律失败。失败只记录进程状态、隔离token是否存在、accounts/profile文件类别、标准输出字节计数、尝试次数和探针分类；无路径、内容和数据。负向无token拒启动、原有CDP成功、隔离账户及profile、五项候选/更新关闭、64命令未编入全部保留。无生产代码/DevTools/权限、workflow变更。

Host实际 Node24.24 38/38 = 原五组32 + 新6（原脚本RED；真实合成文件、link、无敏感内容、模拟时钟、非OK/退出/晚到不能通过）；**未运行 Windows**。现场使用独立VM、冻结源与原Release构建流程，同一明确EXE、保留原pre/post provenance；仅替换本候选诊断脚本后执行本地隔离冒烟。不得覆盖日用/启动普通档案，不放宽安全门。若阻塞，先根据脱敏阶段和VM实际窗口/进程证据分类；在定位根因前不自动重跑远端。候选不创建PR，无触发第三轮CI。
