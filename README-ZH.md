# Liquid UI

[English](https://github.com/maui-rs/liquid_ui) · 简体中文

Liquid UI 为 [MAUI](https://github.com/maui-rs/maui) 提供玻璃材质、交互控件和弹簧动画。

## 快速开始

在 MAUI 项目目录下运行以下命令：

```sh
maui add liquid_ui
```

在 MAUI 视图中添加一个按钮。

```rust
use liquid_ui::{Glass, GlassButton};
use maui::{IntoElement, Styled, px, rgba};

fn action() -> impl IntoElement {
    GlassButton::new("save", "保存", |_, _, _| println!("保存"))
        .glass(Glass::regular().capsule().tint(rgba(0x087cffe0)))
        .w(px(110.))
}
```

## 组件

| 用途 | 组件 | 功能 |
| --- | --- | --- |
| 操作 | `GlassButton`、`GlassSwitch`、`GlassCheckbox` | 普通、强调和危险操作按钮，图标提示，开关及三态复选框。 |
| 文本 | `GlassTextField`、`GlassAutocomplete` | 搜索、密码、多行编辑、输入校验、清空和联想选择。 |
| 数值 | `GlassSlider`、`GlassRangeSlider`、`GlassStepper` | 横竖滑杆、双滑块范围选择、步长和数值格式。 |
| 选择 | `GlassPicker`、`GlassChoiceList`、`GlassTabs` | 下拉选择、单选、多选、分段控件和标签页。 |
| 日期和时间 | `GlassDatePicker`、`GlassTimePicker` | 日期范围、可选日期、每周起始日、12 或 24 小时制和分钟间隔。 |
| 颜色 | `GlassColorPicker`、`GlassColorEditor` | 命名色板和 RGB 通道调节，可单独关闭透明度编辑。 |
| 分组 | `GlassList`、`GlassRow`、`GlassDisclosure` | 分组列表、表单、带前后内容的行和可折叠区域。 |
| 大量数据 | `GlassGrid`、`GlassTable` | 按需渲染网格和表格，支持双向滚动、列排序请求和行选择。 |
| 导航 | `GlassNavigationBar`、`GlassToolbar`、`GlassPage` | 导航栏、成组操作、详情页及带结果的返回。 |
| 分栏与翻页 | `GlassSidebar`、`GlassSplitView`、`GlassPager` | 侧栏在窄屏下折叠为选择菜单，分页内容支持滑动切换。 |
| 菜单与弹层 | `GlassMenu`、`GlassPanel` | 操作菜单、对话框、确认提示、锚定气泡和可拖动的底部面板。 |
| 反馈 | `GlassProgress`、`GlassGauge`、`GlassBadge`、`GlassNotice`、`GlassEmptyState` | 进度条、加载指示器、仪表、徽标、排队提示和空状态。 |

控件由视图持有当前值。收到变更回调后更新状态并调用 `cx.notify()`。为控件提供稳定且在同一层级唯一的 ID，以保留焦点和动画状态。给图标按钮传入有意义的标签，读屏仍可读出操作名称。

## 玻璃与动效

`GlassSurface` 可承载任意 MAUI 内容。使用 `.interactive(true)` 让高光跟随指针。将多个 `GlassShape` 放入同一个 `GlassContainer`，相邻形状会自然融合。通过 `GlassTransition` 选择几何过渡、原地缩放或立即切换。用 `GlassScene` 为一组控件设置 `GlassTheme` 和 `GlassSettings`。

文字较多时优先使用 `Glass::regular()`，图片上可以使用 `Glass::clear()`。`Glass::identity()` 仅保留内容。可调节着色、边缘折射、中心放大、色散和高光。长度使用逻辑像素。

背景折射需要 Metal 或 WGPU 后端。系统的减少动态效果、减少透明度和高对比度偏好优先。

## 组件示例

在[官方示例](https://maui.rs/zh/examples#liquid_ui)的 Library 页面体验组件。
