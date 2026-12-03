use crate::{Keyboard, ModuleDetector, Modules, Storage, Timer, Ui};

pub struct App<S, U, KB, T, M, MD>
where
    MD: ModuleDetector,
{
    storage: S,
    ui: U,
    keyboard: KB,
    timer: T,
    modules: M,
    module_detector: MD,
    active_module: Option<MD::Id>,
}

impl<S, U, KB, T, M, MD> App<S, U, KB, T, M, MD>
where
    S: Storage,
    U: Ui,
    KB: Keyboard,
    T: Timer,
    MD: ModuleDetector,
    M: Modules<U::FrameBuffer, U::ColorPalette, Id = MD::Id, Key = KB::Key>,
    MD::Id: PartialEq + Copy,
{
    #[must_use]
    pub const fn new(
        storage: S,
        ui: U,
        keyboard: KB,
        timer: T,
        module_detector: MD,
        modules: M,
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

    fn update_module(&mut self) -> MD::Id {
        let id = self.module_detector.detect();

        if self.active_module != Some(id) {
            if let Some(prev_id) = self.active_module.replace(id) {
                self.modules.get_mut(prev_id).unmount(&mut self.storage);
            }
            self.modules.get_mut(id).mount(&mut self.storage);
        }

        id
    }

    pub fn step(&mut self) {
        let delta = self.timer.elapsed_time();
        let id = self.update_module();
        let module = self.modules.get_mut(id);

        if let Some(event) = self.keyboard.poll_event() {
            module.input(event);
        }
        module.process(delta);
        self.ui.render(&module.render());
    }

    pub fn run(mut self) -> ! {
        loop {
            self.step();
        }
    }
}
