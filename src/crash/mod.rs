/*!******************************************************************************
 * Copyright (c) 2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

mod panic_hook;
mod report;
mod supervisor;

/* ========================================================================== */

pub use panic_hook::install_panic_hook;
pub use supervisor::RESTART_EXIT_CODE;
pub use supervisor::is_supervised;
pub use supervisor::supervise;
