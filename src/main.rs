use gpui::*;
use gpui_component::{
    IconName, Root, Side, Sizable, button::{Button, ButtonVariants}, form::{field, v_form}, input::{Input, InputState}, sidebar::{Sidebar, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu, SidebarMenuItem}
};

struct HelloWorld {
    name: Entity<InputState>,
}

impl HelloWorld {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name_state = cx.new(|cx| InputState::new(window, cx));
        Self { name: name_state }
    }
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .child(
                Sidebar::new(Side::Left)
                    .header(SidebarHeader::new().child("My Application"))
                    .child(
                        SidebarGroup::new("Navigation").child(
                            SidebarMenu::new()
                                .child(
                                    SidebarMenuItem::new("Dashboard")
                                        .icon(IconName::LayoutDashboard)
                                        .on_click(|_, _, _| println!("Dashboard clicked")),
                                )
                                .child(
                                    SidebarMenuItem::new("Settings")
                                        .icon(IconName::Settings)
                                        .on_click(|_, _, _| println!("Settings clicked")),
                                ),
                        ),
                    )
                    .footer(SidebarFooter::new().child("User Profile")),
            )
            .child(
                div().size_full().child(
                    v_form()
                        .large()
                        .child(field().label("Name").child(Input::new(&self.name)))
                        .child(field().child(Button::new("btn-primary").primary().label("Senden"))),
                ),
            )
    }
}

fn main() {
    let app = Application::new().with_assets(gpui_component_assets::Assets);
    app.run(|cx: &mut App| {
        gpui_component::init(cx);
        cx.open_window(WindowOptions::default(), |window, cx| {
            let view = cx.new(|cx| HelloWorld::new(window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        })
        .unwrap();
    });
}
