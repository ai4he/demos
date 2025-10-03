# Quick Start Guide

## 🚀 Run the Testbed

```bash
./serve.sh
```

Then open **http://localhost:8080** in your browser.

## 🎯 Try It Out

### 1. Run a Single Workload

Click any workload card:
- **Integer Operations** - See binary dominate
- **Complex Rotations** - See base 2i win by 10-15%
- **FFT Transform** - See base 2i advantages
- **Image Rotation** - See geometric transformation efficiency

### 2. Run Complete Suite

Click **"Run Complete Suite"** button to execute all workloads and compare results across representations.

### 3. Try Adaptive Router

Click **"Adaptive Router Mode"** to see intelligent workload routing in action. The router will:
1. Profile each workload
2. Choose optimal representation
3. Track decisions and statistics

## 📊 Understanding Results

### Metrics Table

| Metric | Meaning |
|--------|---------|
| **Cycles** | Execution time (lower is better) |
| **Speedup** | Performance vs binary (>1.0 is faster) |
| **Energy (mJ)** | Power consumption (lower is better) |
| **Cache Misses** | Memory subsystem efficiency |
| **Branch Mispredicts** | Control flow efficiency |
| **Bits Used** | Data compaction |

### What to Look For

✅ **Integer Workload**: Binary should be 2-4x faster
✅ **Complex Workload**: Base 2i should be 10-15% faster
✅ **FFT Workload**: Base 2i should be 15-25% faster
✅ **Image Rotation**: Base 2i should be 20-25% faster

## 🔬 Key Findings

### Base 2i Wins When:
- 90° rotations are frequent
- Complex number arithmetic dominates
- Trigonometric operations are expensive
- **Speedup**: 10-25% in favorable workloads

### Binary Wins When:
- Integer arithmetic
- General-purpose computing
- Mixed workload types
- **Speedup**: 100-300% over alternatives

### Base 12:
- Reduces rounding errors 2-5% for specific fractions
- Conversion overhead limits practical benefits
- Interesting for financial/accounting domains

## 🎨 Visualizations

The interface provides:

1. **Bar Charts**: Compare cycle counts, energy, cache behavior
2. **Pie Charts**: See operation breakdown (native vs conversion)
3. **Multi-Series**: Cross-workload performance comparison
4. **Router Stats**: Decision tracking and optimization patterns

## ⚙️ Adjust Parameters

**Data Size**: Controls sample size
- Small (100-1,000): Fast execution, noisy results
- Medium (10,000): Good balance
- Large (100,000-1,000,000): Statistical accuracy, slower

## 🧪 Experiments to Try

### 1. Scaling Behavior
- Run same workload with data sizes: 1K, 10K, 100K
- Observe: Do speedups remain constant?

### 2. Cache Effects
- Run with 10K (fits in cache) vs 1M (exceeds cache)
- Observe: How do cache misses affect relative performance?

### 3. Router Learning
- Run adaptive mode multiple times
- Observe: Does average speedup improve?

## 📈 Expected Performance

Based on typical results for n=10,000:

| Workload | Binary | Base 12 | Base 2i | Winner |
|----------|--------|---------|---------|--------|
| Integer | 10K cycles | 40K | 70K | Binary (4x) |
| Fractional | 20K | 40K | 80K | Binary (2x) |
| **Complex** | **80K** | 110K | **70K** | **Base 2i (1.14x)** ⭐ |
| **FFT** | **150K** | 180K | **120K** | **Base 2i (1.25x)** ⭐ |
| **Image Rot** | **50K** | 70K | **40K** | **Base 2i (1.25x)** ⭐ |

## 🛠️ Rebuilding

If you modify Rust code:

```bash
wasm-pack build --target web --release
./serve.sh
```

## 🐛 Troubleshooting

**Problem**: Charts don't appear
- **Solution**: Check browser console for errors, ensure Chart.js CDN loads

**Problem**: Workload takes too long
- **Solution**: Reduce data size to 1,000-10,000

**Problem**: Results seem inconsistent
- **Solution**: Run multiple times, WASM has JIT warmup

**Problem**: Build fails
- **Solution**: Ensure Rust and wasm-pack are installed:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  cargo install wasm-pack
  ```

## 📚 Learn More

- **README.md**: Project overview and research findings
- **ARCHITECTURE.md**: Technical implementation details
- **src/**: Rust source code with inline comments

## 🎓 Research Value

This testbed demonstrates:

1. **Empirical validation** of alternative representation claims
2. **Specific niches** where non-binary excels
3. **Quantified tradeoffs** between representations
4. **Adaptive routing** as optimization strategy

Use it to:
- Understand numerical representation tradeoffs
- Identify when alternative bases make sense
- Design domain-specific architectures
- Develop intelligent workload routing

## 💡 Next Steps

1. **Run all workloads** to see the full picture
2. **Try adaptive router** to see intelligent selection
3. **Read ARCHITECTURE.md** for implementation details
4. **Extend with custom workloads** for your domain

Enjoy exploring the testbed! 🔬
