use crate::api::{Keyboard, ModuleDetector, ModuleId, Storage, Time, Ui};
use crate::modules::Modules;

pub struct App<'a, S, U, K, T, M> {
    storage: S,
    ui: U,
    keyboard: K,
    time: T,
    modules: Modules<'a>,
    module_detector: M,
    active_module: Option<ModuleId>,
}

impl<'a, S, U, K, T, M> App<'a, S, U, K, T, M>
where
    S: Storage,
    U: Ui,
    K: Keyboard,
    T: Time,
    M: ModuleDetector,
{
    #[must_use]
    pub const fn new(
        storage: S,
        ui: U,
        keyboard: K,
        time: T,
        module_detector: M,
        modules: Modules<'a>,
    ) -> Self {
        Self {
            storage,
            ui,
            keyboard,
            time,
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
            let delta = self.time.elapsed_time();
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
