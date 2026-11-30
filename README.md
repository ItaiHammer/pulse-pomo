<h1 align="center">
  <picture align="center">
    <source media="(prefers-color-scheme: dark)" srcset="./assets/pulse-readme-dark.svg">
    <img src="./assets/pulse-readme-light.svg" alt="Pulse" width="150">
  </picture>
</h1>

<p align="center">
  An experimental, stylized Pomodoro timer.
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://github.com/anomalyco/rune"><img src="https://img.shields.io/badge/Rune-242424" alt="Rune"></a>
  <img src="https://img.shields.io/badge/status-experimental-blueviolet" alt="Experimental">
  <img src="https://img.shields.io/badge/license-MIT-green" alt="MIT">
</p>

---

## 📖 About

Pulse is an experimental desktop Pomodoro timer built with Rust and Rune. With Pulse I really wanted to put an emphasis on having a minimal design and a calming user experience.

I wanted to develop Pulse as a personal project to improve at Rust and learn the Rune UI framework.

---

## ✨ Features

- Minimal UI
- Pomodoro timer

---

## 🧩 Roadmap

- [x] Functional countdown
- [x] Reset and skip controls
- [x] Keyboard shortcuts
- [x] Overtime tracking
- [x] Focus and break sessions
- [x] Session statistics and summary
- [x] Animated particle visualization
- [ ] State-based orb animations and transitions
- [ ] Procedural halftone smoke background
- [ ] State-based background animations and transitions
- [ ] Polished session summary with data visualizations
- [ ] Procedural ambient music

---

## 🛠️ Technologies Used

- **[Rust](https://www.rust-lang.org/)**: App logic
- **[Rune](https://github.com/anomalyco/rune)**: UI and GPU rendering

---

## 📚 Getting Started

Make sure you have Rust and Cargo installed.

```bash
git clone https://github.com/ItaiHammer/pulse-pomo.git
cd pulse-pomo
cargo run
```

> **Note:** Rune is currently in pre-release. Pulse uses a pinned development revision. Development is currently tested on Windows.

---

## 📜 License

Pulse is licensed under the [MIT License](LICENSE).

### Third-Party Assets

- Uses [Tabler Icons](https://tabler.io/icons), licensed under the [MIT License](https://github.com/tabler/tabler-icons/blob/main/LICENSE)
