use std::cell::Ref;
use std::time::Duration;

use gpui_kit::{Context, Task};

use super::group::{Group, group};
use crate::core::{Launcher, Shared, shared};
use crate::platform::{DeviceReader, DeviceUsage, Port, ProcessReader, open_ports};

const FIRST_PAUSE: Duration = Duration::from_millis(400);
const PAUSE: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Reader {
    processes: ProcessReader,
    device: Option<Option<DeviceReader>>,
}

#[derive(Default)]
pub struct Snapshot {
    pub groups: Vec<Group>,
    pub ports: Vec<Port>,
    pub usage: Option<DeviceUsage>,
}

impl Snapshot {
    fn read(reader: &mut Reader) -> Self {
        let ports = open_ports();
        let own = std::process::id();
        let processes = reader.processes.read().into_iter().filter(|process| process.id.number != own).collect();
        let usage = reader.device.get_or_insert_with(DeviceReader::new).as_mut().map(DeviceReader::read);
        Snapshot { groups: group(processes, &ports), ports, usage }
    }

    pub fn group_of(&self, process: u32) -> Option<&Group> {
        self.groups.iter().find(|group| group.ids.iter().any(|id| id.number == process))
    }
}

#[derive(Clone)]
pub struct Watcher {
    page: &'static str,
    seen: Shared<Option<Snapshot>>,
    reading: Shared<Option<Task<()>>>,
}

impl Watcher {
    pub fn new(page: &'static str) -> Self {
        Watcher { page, seen: shared(None), reading: shared(None) }
    }

    pub fn seen(&self) -> Ref<'_, Option<Snapshot>> {
        self.seen.borrow()
    }

    pub fn start(&self, cx: &mut Context<Launcher>) {
        if self.reading.borrow().is_some() {
            return;
        }
        let (page, seen) = (self.page, self.seen.clone());
        let reading = cx.spawn(async move |launcher, cx| {
            let mut reader = Reader::default();
            let mut pause = FIRST_PAUSE;
            loop {
                let read = cx.background_executor().spawn(async move {
                    let snapshot = Snapshot::read(&mut reader);
                    (reader, snapshot)
                });
                let (used, snapshot) = read.await;
                reader = used;
                *seen.borrow_mut() = Some(snapshot);
                let is_visible = launcher.update(cx, |launcher, cx| launcher.show_news(page, cx));
                if !is_visible.unwrap_or(false) && pause == PAUSE {
                    return;
                }
                cx.background_executor().timer(pause).await;
                pause = PAUSE;
            }
        });
        *self.reading.borrow_mut() = Some(reading);
    }

    pub fn look_again(&self, cx: &mut Context<Launcher>) {
        if self.reading.borrow_mut().take().is_some() {
            self.start(cx);
        }
    }

    pub fn stop(&self) {
        *self.reading.borrow_mut() = None;
        *self.seen.borrow_mut() = None;
    }
}
