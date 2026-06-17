# PoC（Proof of Contribution）多维贡献证明完整数学体系

## 前置定义符号全集

| 符号 | 含义 |
|------|------|
| $P_i$ | 第 $i$ 个网络参与者（算力/数据/代码/模型/运维五类角色） |
| $t$ | 当期结算周期（小时/天） |
| $\vec{C_i^t}$ | 参与者 $i$ 在周期 $t$ 的原始贡献分项向量 |
| $\vec{w}$ | 五类贡献基础权重系数（全局链上可治理修改） |
| $S(P_i)$ | 稀缺度衰减函数，抑制大户垄断 |
| $E(D)$ | 数据集信息熵，衡量数据有效信息量 |
| $F(M)$ | 模型增益校验函数（精度提升、推理效率） |
| $Z_{kp}$ | ZKP验证布尔值，1=贡献真实有效，0=造假 |
| $R_i$ | 参与者 $i$ 当期总有效贡献分 |
| $Pool_t$ | 周期 $t$ 全网总手续费激励池金额 |
| $AllR_t$ | 全网当期总有效贡献分 |
| $Share_i$ | 参与者 $i$ 当期可分得激励 |
| $\alpha$ | 长期复利分红衰减系数（历史贡献分红用） |

---

## 1. 五大贡献分项原始计量公式

### （1）算力贡献 $C_{gpu}$

$$C_{gpu} = GPU_{flops} \times Time_{work} \times Z_{kp,gpu}$$

- $GPU_{flops}$：设备有效浮点算力
- $Time_{work}$：分布式训练/推理在线时长
- $Z_{kp,gpu}$：零知识算力证明校验标记，造假直接置0

### （2）数据贡献 $C_{data}$

$$C_{data} = Data_{size} \times E(D) \times Z_{kp,data}$$

信息熵计算公式（离散数据集）：

$$E(D) = -\sum_{x \in D} p(x) \log_2 p(x)$$

- 熵越高代表数据分布独特、稀缺
- 垃圾重复数据熵趋近0，贡献分极低

### （3）代码/算法贡献 $C_{code}$

$$C_{code} = Opt_{gain} \times Commit_{verify} \times Long_{stable}$$

- $Opt_{gain}$：AI训练速度/推理精度提升量化值
- $Commit_{verify}$：默克尔树代码提交校验
- $Long_{stable}$：代码稳定运行无bug时长系数

### （4）模型贡献 $C_{model}$

$$C_{model} = F(M) \times Usage_{call} \times Fingerprint_{valid}$$

- $F(M)$：对比基准模型的精度/效率增益
- $Usage_{call}$：全网调用次数
- $Fingerprint_{valid}$：密码学模型指纹无后门校验标记

### （5）运维/节点治理贡献 $C_{ops}$

$$C_{ops} = Node_{uptime} \times Audit_{score} \times Vote_{weight}$$

- 节点在线时长、安全审计完成量、DAO提案投票参与度加权

---

## 2. 单参与者当期原始总贡献

$$Raw_i = w_{gpu}C_{gpu} + w_{data}C_{data} + w_{code}C_{code} + w_{model}C_{model} + w_{ops}C_{ops}$$

其中 $w_{gpu}, w_{data}, w_{code}, w_{model}, w_{ops}$ 为链上治理可调基础权重，总和归一化=1。

---

## 3. 反垄断稀缺衰减函数（核心防大户数学约束）

### 单一参与者总原始贡献占全网比例

$$P_i = \frac{Raw_i}{\sum_{j} Raw_j}$$

### 衰减函数

$$S(P_i) = e^{-k \cdot P_i}, \quad k > 1 \text{（全局常数）}$$

- $P_i$ 越大，$S(P_i)$ 指数下降
- 头部参与者单位贡献收益持续稀释
- 天然阻止大厂垄断

---

## 4. 当期有效贡献分（最终结算依据）

$$R_i = Raw_i \cdot S(P_i)$$

---

## 5. 当期激励分配公式

### 单人当期直接分成

$$Share_i = Pool_t \cdot \frac{R_i}{AllR_t}$$

其中 $AllR_t = \sum_{j} R_{j,t}$

---

## 6. 历史贡献复利分红（长期维护激励）

每周期国库20%资金进入永久复利池，历史贡献加权：

$$HistR_i(\tau) = \sum_{t=0}^{\tau} R_{i,t} \cdot Decay(\tau - t)$$

### 衰减函数

$$Decay(\Delta t) = \frac{1}{1 + \alpha \cdot \Delta t}$$

- $\Delta t$：距离贡献周期时长
- 早期贡献长期持续分红，激励开发者长期维护底层

---

## 7. 博弈论惩罚公式（恶意投毒/造假）

若ZKP/AI审计判定恶意行为：

$$R_i' = R_i \cdot Penalty, \quad Penalty \in [0, 0.3]$$

- 严重后门、伪造算力直接 $Penalty = 0$
- 当期全部激励罚没转入安全储备金

---

## 8. 共识判定数学阈值

全网验证节点对贡献分投票，超过2/3节点默克尔树+ZKP校验一致，当期分配结果不可逆上链存储。

---

## 附录：数学性质证明

### 性质1：稀缺衰减函数单调递减

$$S'(P_i) = -k \cdot e^{-k \cdot P_i} < 0$$

证明：因 $k > 0$，故导数恒负，函数单调递减。

### 性质2：防垄断性

设头部参与者 $P_i > P_j$，则：

$$\frac{S(P_i)}{S(P_j)} = e^{-k(P_i - P_j)} < 1$$

头部参与者单位贡献收益永远低于平均水平。

### 性质3：激励池守恒

$$\sum_i Share_i = Pool_t \cdot \frac{\sum_i R_i}{AllR_t} = Pool_t$$

所有激励分配后等于激励池总额，激励池零和。
