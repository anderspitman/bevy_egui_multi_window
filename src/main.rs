use bevy::{
    prelude::*,
    render::camera::RenderTarget,
    window::{PresentMode, WindowRef, WindowResolution},
};
use bevy_egui::{
    EguiContext, EguiGlobalSettings, EguiPlugin, EguiInput, EguiFullOutput,
    EguiContextSettings, EguiStartupSet 
};

#[derive(Default, Resource)]
struct WindowCount {
    current_count: isize,
    desired_count: isize,
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .init_resource::<WindowCount>()
        .add_plugins(EguiPlugin::default())
        .add_systems(PreStartup, setup_sys.before(EguiStartupSet::InitContexts))
        .add_systems(Update, spawn_windows_system.before(configure_context_system))
        .add_systems(Update, configure_context_system)
        .add_systems(Update, window_sys.after(configure_context_system));
    app.run();
}


fn setup_sys(
    mut commands: Commands,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
    mut window_count: ResMut<WindowCount>,
) {
    window_count.current_count = 1;
    window_count.desired_count = 0;

    egui_global_settings.auto_create_primary_context = false;

    let egui_ctx = EguiContext::default();

    commands.spawn((
        Camera2d::default(),
        egui_ctx,
    ));
}

fn spawn_windows_system(
    mut commands: Commands,
    mut window_count: ResMut<WindowCount>
) {
    while window_count.desired_count > 0 {
        let order = window_count.current_count;
        spawn_window(&mut commands, order);
        window_count.current_count += 1;
        window_count.desired_count -= 1;
    }
}


fn configure_context_system(egui_settings_query: Query<&mut EguiContextSettings>) {
    for mut egui_settings in egui_settings_query {
        egui_settings.run_manually = true;
    }
}

fn window_sys(
    mut window_count: ResMut<WindowCount>,
    query: Query<(Entity, &mut EguiContext, &mut EguiInput, &mut EguiFullOutput), With<Camera>>)
{
    for (entity, mut egui_ctx, mut egui_input, mut egui_output) in query {
        let ctx = egui_ctx.get_mut().clone();
        dbg!(&entity);
        let output = ctx.run(egui_input.take(), |ctx| {
            bevy_egui::egui::Window::new("Hi there").show(&ctx, |ui| {
                ui.label("Hi there");

                if ui.button("Spawn Window").clicked() {
                   window_count.desired_count += 1;
                }
            });
        });

        **egui_output = Some(output);
    }
}

fn spawn_window(commands: &mut Commands, order: isize) {
    let secondary_egui_ctx = EguiContext::default();

    let secondary_window = commands.spawn(Window {
        title: "Nother window".to_owned(),
        resolution: WindowResolution::new(800.0, 600.0),
        present_mode: PresentMode::AutoVsync,
        ..Default::default()
    });

    let window_id = secondary_window.id();

    commands.spawn((
        Camera2d::default(),
        Camera {
            target: RenderTarget::Window(WindowRef::Entity(window_id)),
            order: order,
            ..Default::default()
        },
        secondary_egui_ctx,
    ));
}
