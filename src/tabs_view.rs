use gpui_kit::component::{button::*, tab::*, *};
use gpui_kit::*;

pub struct TabsView {
    active_tab: usize,
    tabs: Vec<String>,
}

impl TabsView {
    pub fn new(tabs: Vec<String>) -> Self {
        Self {
            tabs,
            active_tab: 0,
        }
    }

    fn close_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        self.tabs.remove(ix);

        if ix < self.active_tab {
            self.active_tab -= 1;
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len().saturating_sub(1);
        }
        cx.notify();
    }
}

impl Render for TabsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TabBar::new("tabsview")
            .selected_index(self.active_tab)
            .on_click(cx.listener(|view, index: &usize, _, cx| {
                view.active_tab = *index;
                cx.notify();
            }))
            .children(self.tabs.iter().enumerate().map(|(ix, name)| {
                Tab::new().label(name.clone()).suffix(
                    Button::new(("close", ix))
                        .ghost()
                        .xsmall()
                        .icon(IconName::Close)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            cx.stop_propagation();
                            view.close_tab(ix, cx);
                        })),
                )
            }))
    }
}
