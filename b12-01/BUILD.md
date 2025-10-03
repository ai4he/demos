# Build and Deployment Guide

This guide explains how to build, run, and deploy the Multi-Radix Performance Benchmark WebAssembly application.

## Prerequisites

Before you begin, ensure you have the following installed:

1. **Rust and Cargo** (latest stable version)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **wasm-pack** (for building Rust to WebAssembly)
   ```bash
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
   ```

3. **A local web server** (choose one):
   - Python 3: `python3 -m http.server`
   - Node.js: `npx serve`
   - Rust: `cargo install simple-http-server`

## Building the Project

### Step 1: Build the WebAssembly Module

From the project root directory, run:

```bash
wasm-pack build --target web
```

This command will:
- Compile the Rust code to WebAssembly
- Generate JavaScript bindings
- Create a `pkg/` directory with all necessary files
- Optimize the WASM binary for size and performance

**Expected output:**
```
[INFO]: Checking for the Wasm target...
[INFO]: Compiling to Wasm...
   Compiling radix-benchmark-wasm v0.1.0
    Finished release [optimized] target(s) in X.XXs
[INFO]: :-) Done in X.XXs
```

### Step 2: Verify the Build

Check that the `pkg/` directory was created:

```bash
ls pkg/
```

You should see:
- `radix_benchmark_wasm.js`
- `radix_benchmark_wasm_bg.wasm`
- `radix_benchmark_wasm.d.ts`
- `package.json`
- `README.md`

## Running Locally

### Option 1: Using Python (Recommended)

```bash
python3 -m http.server 8080
```

Then open your browser to: **http://localhost:8080**

### Option 2: Using Node.js

```bash
npx serve -p 8080
```

Then open your browser to: **http://localhost:8080**

### Option 3: Using Rust simple-http-server

```bash
cargo install simple-http-server
simple-http-server -p 8080
```

Then open your browser to: **http://localhost:8080**

### Important Notes

- **Never use `file://` protocol** - WebAssembly modules require HTTP/HTTPS
- **CORS issues**: Make sure your server supports serving WASM with correct MIME types
- **Browser compatibility**: Use a modern browser (Chrome, Firefox, Safari, Edge)

## Testing the Application

Once the application is running:

1. **Enter two numbers** in the input fields (default: 42 and 17)
2. **Click any benchmark button** (Addition, Multiplication, or Division)
3. **View the results** showing:
   - Computation time for each radix
   - Conversion overhead
   - Total time
   - Educational analysis

4. **Click "Show Analysis"** to see the detailed technical explanation

## Production Deployment

### Static Site Hosting

The application is entirely static and can be deployed to any static hosting service:

#### Option 1: GitHub Pages

1. Push your project to GitHub
2. Go to repository Settings → Pages
3. Select branch and `/root` folder
4. Your site will be available at `https://username.github.io/repo-name`

#### Option 2: Netlify

```bash
# Install Netlify CLI
npm install -g netlify-cli

# Deploy
netlify deploy --prod
```

Drag and drop your project folder or use the CLI.

#### Option 3: Vercel

```bash
# Install Vercel CLI
npm install -g vercel

# Deploy
vercel --prod
```

#### Option 4: Cloudflare Pages

1. Connect your GitHub repository
2. Set build command: `wasm-pack build --target web`
3. Set output directory: `.`
4. Deploy

### Docker Deployment

Create a `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder

WORKDIR /app
COPY . .

RUN curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
RUN wasm-pack build --target web

FROM nginx:alpine
COPY --from=builder /app/index.html /usr/share/nginx/html/
COPY --from=builder /app/pkg /usr/share/nginx/html/pkg/
EXPOSE 80
```

Build and run:

```bash
docker build -t radix-benchmark .
docker run -p 8080:80 radix-benchmark
```

## Rebuilding After Changes

After making changes to the Rust code:

```bash
# Rebuild the WebAssembly module
wasm-pack build --target web

# Refresh your browser (hard reload: Cmd+Shift+R or Ctrl+Shift+R)
```

After making changes to HTML/CSS:
- Simply refresh your browser

## Performance Optimization

### Build Optimizations

For maximum performance, the `Cargo.toml` already includes:

```toml
[profile.release]
opt-level = 3          # Maximum optimization
lto = true            # Link-time optimization
codegen-units = 1     # Better optimization at cost of compile time
```

### Further Size Reduction

If you need a smaller WASM binary:

```bash
# Install wasm-opt
cargo install wasm-opt

# Build with size optimization
wasm-pack build --target web -- --release
wasm-opt -Oz -o pkg/radix_benchmark_wasm_bg.wasm pkg/radix_benchmark_wasm_bg.wasm
```

### Enable Compression

Configure your web server to serve `.wasm` files with gzip/brotli compression:

**Nginx example:**
```nginx
gzip on;
gzip_types application/wasm;
```

**Apache example:**
```apache
AddOutputFilterByType DEFLATE application/wasm
```

## Troubleshooting

### Problem: "Failed to fetch WASM module"

**Solution:** Make sure you're using an HTTP server, not `file://` protocol.

### Problem: "MIME type mismatch"

**Solution:** Ensure your server sends `application/wasm` MIME type for `.wasm` files.

For Python's `http.server`, this is automatic. For custom servers, add:
```
Content-Type: application/wasm
```

### Problem: Blank page or JavaScript errors

**Solution:**
1. Open browser DevTools (F12)
2. Check Console for errors
3. Verify `pkg/` directory exists and contains files
4. Ensure you ran `wasm-pack build --target web`

### Problem: Benchmarks show 0ns or unrealistic times

**Solution:**
- This is expected for very fast operations
- Modern browsers use high-resolution timers with nanosecond precision
- Small variations are normal due to JIT compilation and caching

### Problem: Build fails with "wasm32-unknown-unknown target not found"

**Solution:**
```bash
rustup target add wasm32-unknown-unknown
```

## Development Workflow

Recommended workflow for development:

```bash
# Terminal 1: Watch for Rust changes and rebuild
cargo watch -i pkg -s "wasm-pack build --target web"

# Terminal 2: Serve the application
python3 -m http.server 8080
```

Install `cargo-watch`:
```bash
cargo install cargo-watch
```

## Browser Compatibility

The application works in all modern browsers that support:
- WebAssembly (2017+)
- ES6 Modules
- `performance.now()` API

Tested on:
- Chrome/Edge 79+
- Firefox 79+
- Safari 14+

## Security Considerations

### Content Security Policy (CSP)

For production deployments, add CSP headers:

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'
```

### HTTPS

Always serve over HTTPS in production:
- Most static hosts provide free SSL certificates
- Use Let's Encrypt for custom domains

## Monitoring and Analytics

To track usage, add analytics to `index.html`:

```html
<!-- Google Analytics, Plausible, etc. -->
<script defer data-domain="yourdomain.com" src="https://plausible.io/js/script.js"></script>
```

## Next Steps

- **Customize**: Modify the Rust code to add new operations or radix systems
- **Extend**: Add more benchmark types (floating-point, bitwise operations)
- **Visualize**: Add charts using Chart.js or D3.js
- **Share**: Deploy to production and share your educational tool

## Resources

- [Rust and WebAssembly Book](https://rustwasm.github.io/docs/book/)
- [wasm-pack Documentation](https://rustwasm.github.io/wasm-pack/)
- [WebAssembly MDN](https://developer.mozilla.org/en-US/docs/WebAssembly)
- [wasm-bindgen Guide](https://rustwasm.github.io/wasm-bindgen/)

## License

This is an educational project demonstrating CPU architecture fundamentals and the performance characteristics of different number representation systems.
