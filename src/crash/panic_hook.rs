/*!******************************************************************************
 * Copyright (c) 2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

use std::backtrace::Backtrace;
use std::panic;
use std::thread;

use crate::crash::report::write_report;

/* ========================================================================== */

pub fn install_panic_hook() {
    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        previous_hook(info);

        let current_thread = thread::current();
        let thread_name = current_thread.name().unwrap_or("<unnamed>");
        let message = info.payload_as_str().unwrap_or("Unknown panic");
        let location = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let summary = format!("Thread '{}' panicked at {}: {}", thread_name, location, message);

        let body = format!("{}\n\n{}", summary, Backtrace::force_capture());
        if let Err(err) = write_report("panic", &body) {
            log::error!("Failed to write panic log: {:#?}", err);
        }

        log::error!("{}", summary);
    }));
}
