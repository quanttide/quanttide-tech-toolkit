//! 量潮技术工具箱——跨业务、跨领域流程整合。

mod consult_solution;

pub use consult_solution::{ConsultSolution, criteria};

/// 返回当前包版本号。
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert_eq!(version(), "0.1.0");
    }
}
