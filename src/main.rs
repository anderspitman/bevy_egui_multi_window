use bevy::{
    prelude::*,
    render::camera::RenderTarget,
    window::{PresentMode, WindowRef, WindowResolution},
};
use bevy::ecs::schedule::ScheduleLabel;
use bevy_egui::{
    EguiContext, EguiGlobalSettings, EguiMultipassSchedule, EguiPlugin,
};

#[derive(Debug, Default, Resource)]
struct ScheduleManager {
    current_schedule: Option<ScheduleWindow>,
    num_windows: u32,
}

impl ScheduleManager {
    fn create(&mut self) -> ScheduleData {
        let result = match self.num_windows {
            // Would need to duplicate this to hard code the max number of windows we plan to
            // support. ew
            0 => ScheduleData {
                window: ScheduleWindow::Window1,
                schedule: EguiMultipassSchedule::new(ScheduleWindow::Window1),
            },
            1 => ScheduleData {
                window: ScheduleWindow::Window2,
                schedule: EguiMultipassSchedule::new(ScheduleWindow::Window2),
            },
            _ => todo!(), 
        };

        self.num_windows += 1;

        result
    }
}

struct ScheduleData {
    // Have to include window and schedule because I couldn't figure
    // out how to query against ScheduleWindow once it's been interned into
    // EguiMultipassSchedule
    window: ScheduleWindow,
    schedule: EguiMultipassSchedule,
}

#[derive(Component, ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
enum ScheduleWindow {
    Window1,
    Window2,
}

// These systems set a global value which lets us determine which schedule is
// currently running
fn set_context_pass_win1(mut wm: ResMut<ScheduleManager>) {
    wm.current_schedule = Some(ScheduleWindow::Window1);
}
fn set_context_pass_win2(mut wm: ResMut<ScheduleManager>) {
    wm.current_schedule = Some(ScheduleWindow::Window2);
}


fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .add_plugins(EguiPlugin::default())
        .init_resource::<ScheduleManager>()
        .add_systems(Startup, create_new_window_system)
        .add_systems(ScheduleWindow::Window1, set_context_pass_win1.before(window_sys))
        .add_systems(ScheduleWindow::Window1, window_sys)
        .add_systems(ScheduleWindow::Window2, set_context_pass_win2.before(window_sys))
        .add_systems(ScheduleWindow::Window2, window_sys);
    app.run();
}

fn create_new_window_system(
    mut commands: Commands,
    mut window_manager: ResMut<ScheduleManager>,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
) {
    // Disable the automatic creation of a primary context to set it up manually.
    egui_global_settings.auto_create_primary_context = false;

    let egui_sched1 = window_manager.create();

    // Spawn a camera for the primary window.
    commands.spawn((
        Camera2d::default(),
        egui_sched1.schedule,
        egui_sched1.window,
    ));

    let egui_sched2 = window_manager.create();

    // Spawn the second window and camera.
    let second_window_id = commands
        .spawn(Window {
            title: "Second window".to_owned(),
            resolution: WindowResolution::new(800.0, 600.0),
            present_mode: PresentMode::AutoVsync,
            ..Default::default()
        })
        .id();
    commands.spawn((
        Camera2d::default(),
        Camera {
            target: RenderTarget::Window(WindowRef::Entity(second_window_id)),
            ..Default::default()
        },
        egui_sched2.schedule,
        egui_sched2.window,
    ));
}

fn window_sys(world: &mut World) {

    let schedule_man = if let Some(schedule_man) = world.get_resource::<ScheduleManager>() {
        schedule_man
    }
    else {
        return;
    };

    let current_schedule = if let Some(current_schedule) = &schedule_man.current_schedule {
        current_schedule.clone()
    }
    else {
        return;
    };

    let mut query = world.query::<(Entity, &ScheduleWindow)>();

    let mut ent = None;

    // Search through all entities with `ScheduleWindow`. If we find one that
    // matches the currently running schedule, then we know we can get the egui
    // context below for rendering.
    for (entity, window_context_pass) in query.iter(world) {
        if current_schedule == *window_context_pass {
            ent = Some(entity);
            break;
        }
    }

    if let Some(ent) = ent {
        let egui_ctx = &mut world.get_mut::<EguiContext>(ent).expect("no egui ctx");
        bevy_egui::egui::Window::new("Window")
            .vscroll(true)
            .show(egui_ctx.get_mut(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("Hi there");
                });
            });
    }
    else {
        return;
    }
}
