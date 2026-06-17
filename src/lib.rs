//! PoC (Proof of Contribution) 多维贡献证明数学引擎
//!
//! 实现五大贡献分项计量、稀缺衰减函数、历史复利分红、博弈惩罚等核心公式

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;

/// 五类贡献角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContributionType {
    Gpu,   // 算力贡献
    Data,  // 数据贡献
    Code,  // 代码贡献
    Model, // 模型贡献
    Ops,   // 运维贡献
}

impl ContributionType {
    pub fn all() -> [Self; 5] {
        [Self::Gpu, Self::Data, Self::Code, Self::Model, Self::Ops]
    }
}

/// 贡献权重系数（全局链上可治理修改）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weights {
    pub w_gpu: Decimal,
    pub w_data: Decimal,
    pub w_code: Decimal,
    pub w_model: Decimal,
    pub w_ops: Decimal,
}

impl Default for Weights {
    fn default() -> Self {
        // 默认均匀分布，总和=1
        let unit = Decimal::from(1) / Decimal::from(5);
        Self {
            w_gpu: unit,
            w_data: unit,
            w_code: unit,
            w_model: unit,
            w_ops: unit,
        }
    }
}

impl Weights {
    pub fn get(&self, ct: ContributionType) -> Decimal {
        match ct {
            ContributionType::Gpu => self.w_gpu,
            ContributionType::Data => self.w_data,
            ContributionType::Code => self.w_code,
            ContributionType::Model => self.w_model,
            ContributionType::Ops => self.w_ops,
        }
    }

    /// 验证权重总和归一化
    pub fn validate(&self) -> bool {
        let sum = self.w_gpu + self.w_data + self.w_code + self.w_model + self.w_ops;
        sum == Decimal::from(1)
    }
}

/// 参与者原始贡献分项向量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawContribution {
    pub gpu: Decimal,   // C_gpu
    pub data: Decimal,  // C_data
    pub code: Decimal,  // C_code
    pub model: Decimal, // C_model
    pub ops: Decimal,   // C_ops
}

impl Default for RawContribution {
    fn default() -> Self {
        Self {
            gpu: Decimal::ZERO,
            data: Decimal::ZERO,
            code: Decimal::ZERO,
            model: Decimal::ZERO,
            ops: Decimal::ZERO,
        }
    }
}

impl RawContribution {
    pub fn get(&self, ct: ContributionType) -> Decimal {
        match ct {
            ContributionType::Gpu => self.gpu,
            ContributionType::Data => self.data,
            ContributionType::Code => self.code,
            ContributionType::Model => self.model,
            ContributionType::Ops => self.ops,
        }
    }

    /// 算力贡献：C_gpu = GPU_flops * Time_work * Z_kp_gpu
    pub fn compute_gpu(flops: Decimal, time_work: Decimal, zkp_valid: bool) -> Decimal {
        if zkp_valid {
            flops * time_work
        } else {
            Decimal::ZERO // 造假直接置0
        }
    }

    /// 数据贡献：C_data = Data_size * E(D) * Z_kp_data
    pub fn compute_data(size: Decimal, entropy: Decimal, zkp_valid: bool) -> Decimal {
        if zkp_valid {
            size * entropy
        } else {
            Decimal::ZERO
        }
    }

    /// 代码贡献：C_code = Opt_gain * Commit_verify * Long_stable
    pub fn compute_code(opt_gain: Decimal, commit_verify: Decimal, long_stable: Decimal) -> Decimal {
        opt_gain * commit_verify * long_stable
    }

    /// 模型贡献：C_model = F(M) * Usage_call * Fingerprint_valid
    pub fn compute_model(f_m: Decimal, usage_call: Decimal, fingerprint_valid: bool) -> Decimal {
        if fingerprint_valid {
            f_m * usage_call
        } else {
            Decimal::ZERO
        }
    }

    /// 运维贡献：C_ops = Node_uptime * Audit_score * Vote_weight
    pub fn compute_ops(uptime: Decimal, audit_score: Decimal, vote_weight: Decimal) -> Decimal {
        uptime * audit_score * vote_weight
    }
}

/// 网络参与者
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    pub id: u64,
    pub raw_contribution: RawContribution,
    pub zkp_valid: HashMap<ContributionType, bool>,
}

impl Participant {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            raw_contribution: RawContribution::default(),
            zkp_valid: ContributionType::all()
                .iter()
                .map(|&ct| (ct, true))
                .collect(),
        }
    }

    /// 计算单参与者当期原始总贡献：Raw_i = sum(w_type * C_type)
    pub fn compute_raw(&self, weights: &Weights) -> Decimal {
        let mut raw = Decimal::ZERO;
        for ct in ContributionType::all() {
            let w = weights.get(ct);
            let c = self.raw_contribution.get(ct);
            raw += w * c;
        }
        raw
    }
}

/// PoC贡献证明引擎
pub struct PoCEngine {
    /// 稀缺度衰减函数全局常数 k > 1
    decay_constant_k: Decimal,
    /// 长期复利分红衰减系数 alpha
    decay_alpha: Decimal,
    /// 激励池总额
    pool: Decimal,
    /// 历史贡献复利池
    compound_pool: Decimal,
    /// 惩罚系数范围 [0, 0.3]
    penalty_min: Decimal,
    penalty_max: Decimal,
}

impl Default for PoCEngine {
    fn default() -> Self {
        Self {
            decay_constant_k: Decimal::from(5),  // k > 1，示例值
            decay_alpha: Decimal::from(1),         // alpha = 1，示例值
            pool: Decimal::from(0),               // 初始为零
            compound_pool: Decimal::from(0),      // 初始为零
            penalty_min: Decimal::ZERO,
            penalty_max: Decimal::from(3) / Decimal::from(10), // 0.3
        }
    }
}

impl PoCEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置激励池
    pub fn set_pool(&mut self, pool: Decimal) {
        self.pool = pool;
    }

    /// 添加到激励池
    pub fn add_to_pool(&mut self, amount: Decimal) {
        self.pool += amount;
    }

    /// 稀缺度衰减函数：S(P_i) = e^(-k * P_i)
    /// 核心防大户数学约束
    pub fn scarcity_decay(&self, p_i: Decimal) -> Decimal {
        // S(P_i) = e^(-k * P_i)
        // 使用f64近似计算
        let kp = self.decay_constant_k * p_i;
        let kp_f64 = decimal_to_f64(kp);
        let result_f64 = (-kp_f64).exp();
        f64_to_decimal(result_f64)
    }

    /// 计算参与者有效贡献分：R_i = Raw_i * S(P_i)
    pub fn effective_contribution(&self, raw_i: Decimal, total_raw: Decimal) -> Decimal {
        if total_raw.is_zero() {
            return Decimal::ZERO;
        }
        let p_i = raw_i / total_raw;
        let s_pi = self.scarcity_decay(p_i);
        raw_i * s_pi
    }

    /// 计算参与者当期可分得激励：Share_i = Pool_t * (R_i / AllR_t)
    pub fn compute_share(&self, r_i: Decimal, all_r: Decimal) -> Decimal {
        if all_r.is_zero() {
            return Decimal::ZERO;
        }
        self.pool * (r_i / all_r)
    }

    /// 历史贡献复利分红衰减函数：Decay(dt) = 1 / (1 + alpha * dt)
    pub fn compound_decay(&self, delta_t: i64) -> Decimal {
        let dt = Decimal::from(delta_t);
        Decimal::from(1) / (Decimal::from(1) + self.decay_alpha * dt)
    }

    /// 计算历史贡献加权和：HistR_i(tau) = sum(R_i,t * Decay(tau-t))
    pub fn historical_weighted(&self, history: &[(i64, Decimal)]) -> Decimal {
        // history: (周期, 有效贡献分) 元组列表
        let mut hist_r = Decimal::ZERO;
        for (period, r) in history {
            let decay = self.compound_decay(*period);
            hist_r += *r * decay;
        }
        hist_r
    }

    /// 博弈论惩罚计算：R_i' = R_i * Penalty
    /// Penalty ∈ [0, 0.3]
    pub fn apply_penalty(&self, r_i: Decimal, penalty: Decimal) -> Decimal {
        let penalty = penalty.max(self.penalty_min).min(self.penalty_max);
        r_i * penalty
    }

    /// 验证激励池守恒：sum(Share_i) == Pool_t
    pub fn validate_pool_conservation(&self, shares: &[Decimal]) -> bool {
        let total_shares: Decimal = shares.iter().sum();
        total_shares == self.pool
    }
}

/// 信息熵计算：E(D) = -sum(p(x) * log2(p(x)))
pub fn compute_entropy(probabilities: &[Decimal]) -> Decimal {
    let mut entropy_f64 = 0.0f64;
    for &p in probabilities {
        if p > Decimal::ZERO {
            let p_f64 = decimal_to_f64(p);
            // log2(p) = ln(p) / ln(2)
            let log2_p = p_f64.ln() / 2.0_f64.ln();
            entropy_f64 -= p_f64 * log2_p;
        }
    }
    f64_to_decimal(entropy_f64)
}

/// Decimal -> f64 转换辅助
fn decimal_to_f64(d: Decimal) -> f64 {
    d.to_string().parse().unwrap_or(0.0)
}

/// f64 -> Decimal 转换辅助
fn f64_to_decimal(f: f64) -> Decimal {
    // 保留6位精度
    let rounded = (f * 1_000_000.0).round() / 1_000_000.0;
    FromStr::from_str(&format!("{:.6}", rounded)).unwrap_or(Decimal::ZERO)
}

/// 共识判定：超过2/3节点校验一致
pub fn check_consensus(valid_count: usize, total_nodes: usize) -> bool {
    if total_nodes == 0 {
        return false;
    }
    // 超过2/3 = valid_count > total_nodes * 2 / 3
    let threshold = total_nodes * 2 / 3;
    valid_count > threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weights_default() {
        let weights = Weights::default();
        assert!(weights.validate());
    }

    #[test]
    fn test_scarcity_decay() {
        let engine = PoCEngine::new();
        // P_i = 0.1, k = 5, S = e^(-0.5) ≈ 0.606
        let result = engine.scarcity_decay(Decimal::from(1) / Decimal::from(10));
        // 期望约 0.606
        assert!(result > Decimal::from(6) / Decimal::from(10));
        assert!(result < Decimal::from(7) / Decimal::from(10));
    }

    #[test]
    fn test_entropy() {
        // 均匀分布 p = [0.25, 0.25, 0.25, 0.25], H = 2
        let probs = [
            Decimal::from(1) / Decimal::from(4),
            Decimal::from(1) / Decimal::from(4),
            Decimal::from(1) / Decimal::from(4),
            Decimal::from(1) / Decimal::from(4),
        ];
        let entropy = compute_entropy(&probs);
        assert!(entropy > Decimal::from(19) / Decimal::from(10)); // ≈ 2
        assert!(entropy < Decimal::from(21) / Decimal::from(10));
    }

    #[test]
    fn test_gpu_contribution() {
        let flops = Decimal::from(1000);
        let time = Decimal::from(10);
        let valid = true;
        let result = RawContribution::compute_gpu(flops, time, valid);
        assert_eq!(result, Decimal::from(10000));

        // 造假验证
        let invalid = false;
        let result = RawContribution::compute_gpu(flops, time, invalid);
        assert_eq!(result, Decimal::ZERO);
    }

    #[test]
    fn test_consensus() {
        // 4节点，3个验证通过，应该通过（3 > 4*2/3 = 2.66）
        assert!(check_consensus(3, 4));
        // 3节点，3个验证通过，应该通过（3 > 3*2/3 = 2）
        assert!(check_consensus(3, 3));
        // 3节点，2个验证通过，不通过（2 不大于 2）
        assert!(!check_consensus(2, 3));
    }

    #[test]
    fn test_penalty() {
        let engine = PoCEngine::new();
        let r_i = Decimal::from(100);
        // 正常惩罚
        let result = engine.apply_penalty(r_i, Decimal::from(1) / Decimal::from(10));
        assert_eq!(result, Decimal::from(10));
        // 超出范围
        let result = engine.apply_penalty(r_i, Decimal::from(1)); // 超出0.3
        assert_eq!(result, Decimal::from(30)); // 上限0.3
    }

    #[test]
    fn test_compound_decay() {
        let engine = PoCEngine::new();
        // dt = 0, Decay = 1
        assert_eq!(engine.compound_decay(0), Decimal::from(1));
        // dt = 1, alpha = 1, Decay = 1/2
        let decay = engine.compound_decay(1);
        assert_eq!(decay, Decimal::from(1) / Decimal::from(2));
    }
}
