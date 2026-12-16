//! The watcher over a scripted systemd and a record that only remembers.
//! Nothing sleeps: a watcher that polls past the script panics instead of
//! spinning.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use losos_unit_watch::{End, Patience, Poll, Record, Units, Watch};

#[derive(Default)]
struct Tape {
    polls: VecDeque<Poll>,
    launch_error: Option<String>,
    pauses: u32,
    launched: Vec<String>,
}

#[derive(Clone, Default)]
struct Script(Arc<Mutex<Tape>>);

impl Script {
    fn polling(polls: impl IntoIterator<Item = Poll>) -> Self {
        let script = Script::default();
        script.tape().polls = polls.into_iter().collect();
        script
    }

    fn tape(&self) -> MutexGuard<'_, Tape> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Units for Script {
    fn launch(&mut self, job: &str) -> Result<(), String> {
        let mut tape = self.tape();
        tape.launched.push(job.to_string());
        tape.launch_error.clone().map_or(Ok(()), Err)
    }

    fn poll(&mut self, job: &str) -> Poll {
        self.tape()
            .polls
            .pop_front()
            .unwrap_or_else(|| panic!("polled {job} past the end of the script"))
    }

    fn pause(&mut self) {
        self.tape().pauses += 1;
    }
}

#[derive(Clone, Default)]
struct Book {
    running: Option<String>,
    said: Arc<Mutex<Vec<String>>>,
}

impl Record for Book {
    fn finished(&self, job: &str, end: End) {
        self.said.lock().unwrap().push(format!("{job}: {end:?}"));
    }

    fn launch_failed(&self, job: &str, detail: &str) {
        self.said
            .lock()
            .unwrap()
            .push(format!("{job}: not started, {detail}"));
    }

    fn in_flight(&self) -> Option<String> {
        self.running.clone()
    }
}

#[test]
fn a_finished_unit_is_recorded_with_its_exit_code() {
    let book = Book::default();
    Watch::run(
        "j",
        &mut Script::polling([Poll::Wait, Poll::Done(3)]),
        &book,
    );
    assert_eq!(*book.said.lock().unwrap(), ["j: Exited(3)"]);
}

#[test]
fn a_unit_that_stays_unreadable_has_vanished_after_the_grace() {
    let polls = Patience::UnknownPolls.count();
    let script = Script::polling((0..=polls).map(|_| Poll::Unknown));
    let book = Book::default();
    Watch::run("j", &mut script.clone(), &book);
    assert_eq!(*book.said.lock().unwrap(), ["j: Vanished"]);
    assert_eq!(script.tape().pauses, polls);
}

#[test]
fn a_wait_resets_the_grace() {
    let polls = Patience::UnknownPolls.count();
    let script = Script::polling(
        (0..polls)
            .map(|_| Poll::Unknown)
            .chain([Poll::Wait])
            .chain((0..polls).map(|_| Poll::Unknown))
            .chain([Poll::Done(0)]),
    );
    let book = Book::default();
    Watch::run("j", &mut script.clone(), &book);
    assert_eq!(*book.said.lock().unwrap(), ["j: Exited(0)"]);
}

#[test]
fn a_unit_that_does_not_start_is_recorded_and_not_watched() {
    let script = Script::default();
    script.tape().launch_error = Some("no systemd-run".into());
    let book = Book::default();
    let err = Watch::spawn("j", script.clone(), book.clone()).unwrap_err();
    assert_eq!(err.to_string(), "no systemd-run");
    assert_eq!(
        *book.said.lock().unwrap(),
        ["j: not started, no systemd-run"]
    );
}

#[test]
fn a_started_unit_is_watched_to_its_end() {
    let script = Script::polling([Poll::Wait, Poll::Done(0)]);
    let book = Book::default();
    Watch::spawn("j", script.clone(), book.clone())
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(script.tape().launched, ["j"]);
    assert_eq!(*book.said.lock().unwrap(), ["j: Exited(0)"]);
}

#[test]
fn a_restart_re_attaches_only_to_a_running_job() {
    let idle = Book::default();
    assert!(Watch::reattach(Script::default(), idle).is_none());
    let book = Book {
        running: Some("j".into()),
        ..Book::default()
    };
    Watch::reattach(Script::polling([Poll::Done(1)]), book.clone())
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(*book.said.lock().unwrap(), ["j: Exited(1)"]);
}
