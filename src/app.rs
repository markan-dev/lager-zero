use crate::api::{
    Keyboard,
    Module,
    ModuleDetector,
    ModuleId,
    Storage,
    Time,
    Ui,
};

pub struct App<'a, const N: usize, S, U, K, T, M> {
    storage: S,
    ui: U,
    keyboard: K,
    time: T,
    modules: [&'a mut dyn Module; N],
    module_detector: M,
    active_module: ModuleId,
}

impl<'a, const N: usize, S, U, K, T, M> App<'a, N, S, U, K, T, M>
where
    S: Storage,
    U: Ui,
    K: Keyboard,
    T: Time,
    M: ModuleDetector,
{
    #[must_use]
    pub fn new(
        mut storage: S,
        ui: U,
        keyboard: K,
        time: T,
        module_detector: M,
        modules: [&'a mut dyn Module; N],
    ) -> Self {
        modules[0].mount(&mut storage);
        Self {
            storage,
            ui,
            keyboard,
            time,
            modules,
            module_detector,
            active_module: ModuleId(0),
        }
    }

    fn change_module(&mut self, id: ModuleId) {
        self.modules[self.active_module.0].unmount(&mut self.storage);
        self.modules[id.0].mount(&mut self.storage);
        self.active_module = id;
    }

    pub fn run(mut self) -> ! {
        loop {
            let detected_module = self.module_detector.detect();
            if detected_module != self.active_module {
                self.change_module(detected_module);
            }
            let delta = self.time.elapsed_time();
            let module = &mut self.modules[self.active_module.0];
            if let Some(event) = self.keyboard.poll_event() {
                module.input(event);
            }
            module.process(delta);
            self.ui.render(module.frame_buf());
        }
    }
}
