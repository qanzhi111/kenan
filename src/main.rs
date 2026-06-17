//! PoC 贡献证明系统 - 演示程序
//!
//! 运行方式: cargo run

use poc_contribution::{
    ContributionType, Participant, PoCEngine, RawContribution, Weights,
    compute_entropy,
};
use rust_decimal::Decimal;
use std::collections::HashMap;

fn main() {
    println!("===========================================");
    println!("  PoC 贡献证明系统 - 单机仿真演示");
    println!("===========================================\n");

    // 初始化引擎
    let mut engine = PoCEngine::new();

    // 设置激励池：假设当期手续费收入10000代币
    engine.set_pool(Decimal::from(10000));
    println!("[初始化] 当期激励池: 10000\n");

    // 创建三个不同类型的参与者
    println!("[场景] 创建三类参与者模拟网络\n");

    // 参与者1: 大户算力节点（算力强但应被衰减）
    let mut p1 = Participant::new(1);
    let gpu_flops = Decimal::from(1000000); // 高算力
    let work_time = Decimal::from(24);      // 24小时
    p1.raw_contribution.gpu = RawContribution::compute_gpu(
        gpu_flops,
        work_time,
        true, // ZKP验证通过
    );
    p1.zkp_valid.insert(ContributionType::Gpu, true);

    // 参与者2: 中等数据贡献者
    let mut p2 = Participant::new(2);
    let data_size = Decimal::from(500); // 500GB数据
    let entropy = compute_entropy(&[
        Decimal::from(1) / Decimal::from(10),
        Decimal::from(3) / Decimal::from(10),
        Decimal::from(2) / Decimal::from(10),
        Decimal::from(4) / Decimal::from(10),
    ]); // 信息熵约1.85
    println!("[计算] 数据集信息熵 E(D) = {:.4}", entropy);
    p2.raw_contribution.data = RawContribution::compute_data(
        data_size,
        entropy,
        true,
    );

    // 参与者3: 代码贡献者
    let mut p3 = Participant::new(3);
    p3.raw_contribution.code = RawContribution::compute_code(
        Decimal::from(15),  // 优化带来15%训练速度提升
        Decimal::from(1),   // 默克尔校验通过
        Decimal::from(08),  // 稳定运行0.8年系数
    );

    // 默认权重
    let weights = Weights::default();

    // 计算各参与者原始贡献
    let raw1 = p1.compute_raw(&weights);
    let raw2 = p2.compute_raw(&weights);
    let raw3 = p3.compute_raw(&weights);
    let total_raw = raw1 + raw2 + raw3;

    println!("\n[贡献分计算]");
    println!("-------------------------------------------");
    println!("参与者1 (大户算力): Raw_1 = {:.4}", raw1);
    println!("参与者2 (数据贡献): Raw_2 = {:.4}", raw2);
    println!("参与者3 (代码贡献): Raw_3 = {:.4}", raw3);
    println!("全网总原始贡献:     {:.4}", total_raw);
    println!("-------------------------------------------");

    // 计算稀缺衰减
    println!("\n[稀缺衰减计算 - 防大户垄断]");
    println!("-------------------------------------------");
    let p1_ratio = raw1 / total_raw;
    let p2_ratio = raw2 / total_raw;
    let p3_ratio = raw3 / total_raw;
    println!("P1占比: {:.2}%", p1_ratio * Decimal::from(100));
    println!("P2占比: {:.2}%", p2_ratio * Decimal::from(100));
    println!("P3占比: {:.2}%", p3_ratio * Decimal::from(100));

    let s1 = engine.scarcity_decay(p1_ratio);
    let s2 = engine.scarcity_decay(p2_ratio);
    let s3 = engine.scarcity_decay(p3_ratio);
    println!("\n衰减函数 S(P_i):");
    println!("S(P1) = e^(-5*{:.4}) = {:.4}", p1_ratio, s1);
    println!("S(P2) = e^(-5*{:.4}) = {:.4}", p2_ratio, s2);
    println!("S(P3) = e^(-5*{:.4}) = {:.4}", p3_ratio, s3);

    // 计算有效贡献分
    let r1 = engine.effective_contribution(raw1, total_raw);
    let r2 = engine.effective_contribution(raw2, total_raw);
    let r3 = engine.effective_contribution(raw3, total_raw);
    let total_r = r1 + r2 + r3;

    println!("\n[有效贡献分 R_i = Raw_i * S(P_i)]");
    println!("-------------------------------------------");
    println!("R1 = {:.4} * {:.4} = {:.4}", raw1, s1, r1);
    println!("R2 = {:.4} * {:.4} = {:.4}", raw2, s2, r2);
    println!("R3 = {:.4} * {:.4} = {:.4}", raw3, s3, r3);
    println!("全网总有效贡献: {:.4}", total_r);
    println!("-------------------------------------------");

    // 计算激励分配
    println!("\n[激励分配 Share_i = Pool * (R_i / AllR)]");
    println!("-------------------------------------------");
    let share1 = engine.compute_share(r1, total_r);
    let share2 = engine.compute_share(r2, total_r);
    let share3 = engine.compute_share(r3, total_r);

    println!("参与者1 可分得: {:.2} 代币 ({:.2}%)", share1, share1 / Decimal::from(10000) * Decimal::from(100));
    println!("参与者2 可分得: {:.2} 代币 ({:.2}%)", share2, share2 / Decimal::from(10000) * Decimal::from(100));
    println!("参与者3 可分得: {:.2} 代币 ({:.2}%)", share3, share3 / Decimal::from(10000) * Decimal::from(100));

    let total_share = share1 + share2 + share3;
    println!("\n激励池守恒验证: {:.2} + {:.2} + {:.2} = {:.2}",
             share1, share2, share3, total_share);
    assert!(engine.validate_pool_conservation(&[share1, share2, share3]));
    println!("✓ 激励池守恒检验通过\n");

    // 模拟恶意惩罚场景
    println!("===========================================");
    println!("[惩罚场景] 模拟检测到恶意后门模型");
    println!("===========================================\n");

    let original_r1 = r1;
    let penalty = Decimal::from(1) / Decimal::from(10); // 10%惩罚
    let penalized_r1 = engine.apply_penalty(original_r1, penalty);
    println!("原始有效贡献 R1: {:.4}", original_r1);
    println!("惩罚系数: {:.0}%", penalty * Decimal::from(100));
    println!("惩罚后有效贡献: {:.4}", penalized_r1);
    println!("罚没金额: {:.4} → 进入安全储备金\n", original_r1 - penalized_r1);

    // 历史复利分红演示
    println!("===========================================");
    println!("[历史复利分红] 早期贡献者长期收益");
    println!("===========================================\n");

    let history_p2: Vec<(i64, Decimal)> = vec![
        (10, Decimal::from(100)),  // 10个周期前贡献100
        (5, Decimal::from(80)),    // 5个周期前贡献80
        (0, Decimal::from(50)),    // 当期贡献50
    ];

    let hist_r2 = engine.historical_weighted(&history_p2);
    println!("历史贡献记录 (周期, 贡献分):");
    for (t, r) in &history_p2 {
        let decay = engine.compound_decay(*t);
        println!("  t={}: R={:.2}, Decay={:.4}, 加权={:.4}",
                 t, r, decay, r * decay);
    }
    println!("\n历史加权总贡献 HistR_2 = {:.4}", hist_r2);

    // ZKP验证演示
    println!("===========================================");
    println!("[ZKP验证] 算力证明真假校验");
    println!("===========================================\n");

    let flops = Decimal::from(10000);
    let time = Decimal::from(8);

    let valid_contrib = RawContribution::compute_gpu(flops, time, true);
    let invalid_contrib = RawContribution::compute_gpu(flops, time, false);

    println!("声称算力: {} flops, 工作时长: {}h", flops, time);
    println!("ZKP验证通过: C_gpu = {:.0}", valid_contrib);
    println!("ZKP验证失败: C_gpu = {:.0} (直接置零)", invalid_contrib);

    println!("\n===========================================");
    println!("  演示完成 - PoC数学引擎验证通过");
    println!("===========================================");
}
