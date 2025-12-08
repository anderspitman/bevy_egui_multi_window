use bevy::{
    prelude::*,
    render::camera::RenderTarget,
    window::{PresentMode, WindowRef, WindowResolution},
};
use bevy_egui::{
    EguiContext, EguiGlobalSettings, EguiPlugin, EguiInput, EguiFullOutput,
    EguiContextSettings, EguiStartupSet
};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .add_plugins(EguiPlugin::default())
        .add_systems(PreStartup, (
            setup_sys.before(EguiStartupSet::InitContexts),
            configure_context_system.after(EguiStartupSet::InitContexts)
        ))
        .add_systems(Update, window_sys);
    app.run();
}


fn setup_sys(
    mut commands: Commands,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
) {
    egui_global_settings.auto_create_primary_context = false;

    let egui_ctx = EguiContext::default();

    commands.spawn((
        Camera2d::default(),
        egui_ctx,
    ));

    let secondary_egui_ctx = EguiContext::default();

    let second_window = commands
        .spawn(Window {
            title: "Second window".to_owned(),
            resolution: WindowResolution::new(800.0, 600.0),
            present_mode: PresentMode::AutoVsync,
            ..Default::default()
        });

    let id = second_window.id();

    commands.spawn((
        Camera2d::default(),
        Camera {
            target: RenderTarget::Window(WindowRef::Entity(id)),
            ..Default::default()
        },
        secondary_egui_ctx,
    ));
}


fn configure_context_system(egui_settings_query: Query<&mut EguiContextSettings>) {
    for mut egui_settings in egui_settings_query {
        egui_settings.run_manually = true;
    }
}

fn window_sys(query: Query<(&mut EguiContext, &mut EguiInput, &mut EguiFullOutput), With<Camera>>) {
    for (mut egui_ctx, mut egui_input, mut egui_output) in query {
        let ctx = egui_ctx.get_mut().clone();
        let output = ctx.run(egui_input.take(), |ctx| {
            bevy_egui::egui::Window::new("Hi there").show(&ctx, |ui| {
                ui.label("Hi there");
            });
        });

        **egui_output = Some(output);
    }
}
