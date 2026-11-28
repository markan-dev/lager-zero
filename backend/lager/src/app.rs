use lager_core::{Keyboard, ModuleDetector, ModuleId, Storage, Timer, Ui};

use crate::modules::Modules;

pub struct App<'a, S, U, K, T, M, KEY, WIDGET> {
    storage: S,
    ui: U,
    keyboard: K,
    timer: T,
    modules: Modules<'a, KEY, WIDGET>,
    module_detector: M,
    active_module: Option<ModuleId>,
}

impl<'a, S, U, K, T, M, KEY, WIDGET> App<'a, S, U, K, T, M, KEY, WIDGET>
where
    S: Storage,
    U: Ui<Widget<'a> = WIDGET>,
    K: Keyboard<Key = KEY>,
    T: Timer,
    M: ModuleDetector,
{
    #[must_use]
    pub const fn new(
        storage: S,
        ui: U,
        keyboard: K,
        timer: T,
        module_detector: M,
        modules: Modules<'a, KEY, WIDGET>,
    ) -> Self {
        Self {
            storage,
            ui,
            keyboard,
            timer,
            modules,
            module_detector,
            active_module: None,
        }
    }

    fn update_module(&mut self) {
        let id = self.module_detector.detect();
        if Some(id) == self.active_module {
            return;
        }
        if let Some(prev_id) = self.active_module {
            self.modules.get_mut(prev_id).unmount(&mut self.storage);
        }
        self.modules.get_mut(id).mount(&mut self.storage);
        self.active_module = Some(id);
    }

    pub fn run(mut self) -> ! {
        loop {
            let delta = self.timer.elapsed_time();
            self.update_module();
            if let Some(id) = self.active_module {
                let module = &mut self.modules.get_mut(id);
                if let Some(event) = self.keyboard.poll_event() {
                    module.input(event);
                }
                module.process(delta);
                self.ui.render(&module.render());
            }
        }
    }
}
