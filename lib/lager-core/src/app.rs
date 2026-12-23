use crate::{AppWindows, Keyboard, Storage, Timer, Ui};

pub struct App<S, U, KB, T, W, I> {
    storage: S,
    ui: U,
    keyboard: KB,
    timer: T,
    windows: W,
    active_window: I,
}

impl<S, U, KB, T, W, I> App<S, U, KB, T, W, I>
where
    S: Storage,
    U: Ui,
    KB: Keyboard,
    T: Timer,
    W: AppWindows<U::FrameBuffer, U::ColorPalette, Id = I, Key = KB::Key>,
    I: Default + Copy,
{
    #[must_use]
    pub fn new(
        mut storage: S,
        ui: U,
        keyboard: KB,
        timer: T,
        mut windows: W,
    ) -> Self {
        let active_window = I::default();
        windows.get_mut(active_window).open(&mut storage);
        Self {
            storage,
            ui,
            keyboard,
            timer,
            windows,
            active_window,
        }
    }

    pub fn step(&mut self) {
        let delta = self.timer.elapsed_time();
        let mut window = self.windows.get_mut(self.active_window);

        if let Some(event) = self.keyboard.poll_event()
            && let Some(new_id) = window.input(event)
        {
            window.close(&mut self.storage);
            window = self.windows.get_mut(new_id);
            window.open(&mut self.storage);
            self.active_window = new_id;
        }
        window.process(delta);
        self.ui.render(&window.render());
    }

    pub fn run(mut self) -> ! {
        loop {
            self.step();
        }
    }
}
