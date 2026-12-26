//! Windows: no native containment in this release.
//!
//! A Windows host runs the Linux worker inside WSL 2. A native process would start without a boundary, so it is refused.

use super::Mechanism;

pub fn find() -> Result<Mechanism, String> {
    Err("native Windows workers are not supported. Run the Linux worker inside WSL 2".into())
}
