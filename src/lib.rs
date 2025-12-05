// Copyright 2017 Google Inc.
//
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

pub mod find;

// xargs requires subprocess spawning which is not available on WASI
#[cfg(not(target_os = "wasi"))]
pub mod xargs;
