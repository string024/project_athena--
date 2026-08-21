/* ==========================================================================
   Project Athena — Design System Script
   ========================================================================== */

document.addEventListener("DOMContentLoaded", () => {
  initLanguageThemeSelector();
  initTitleDecryption();
  initInteractiveWidgets();
  initSplashSimulation();
  initPlayground();
  initScrollSpy();
});

/* --- Language / Accent Theme Switcher --- */
function initLanguageThemeSelector() {
  const root = document.documentElement;
  const langButtons = document.querySelectorAll(".lang-btn");
  
  // Custom theme mappings
  const themeColors = {
    native: { primary: "#8a78ff", dim: "#5a4eea" },
    rust: { primary: "#ff7832", dim: "#9e3f00" },
    python: { primary: "#64c8c8", dim: "#3c8282" },
    javascript: { primary: "#ffd83c", dim: "#9e8400" },
    cpp: { primary: "#50b4ff", dim: "#006aa6" }
  };

  langButtons.forEach(btn => {
    btn.addEventListener("click", () => {
      // Toggle active states
      langButtons.forEach(b => b.classList.remove("active"));
      btn.classList.add("active");

      // Apply colors to document variables
      const lang = btn.dataset.lang;
      const theme = themeColors[lang];
      root.style.setProperty("--color-accent", theme.primary);
      root.style.setProperty("--color-accent-dim", theme.dim);
    });
  });
}

/* --- Decrypting Title Scramble Animation --- */
function initTitleDecryption() {
  const title = document.getElementById("decrypt-title");
  if (!title) return;

  const targetText = title.innerText;
  const chars = "ΔΨΩΘΦξζλπσABCDEFGHIJKLMNOPQRSTUVWXYZ";
  let iterations = 0;
  let interval = null;

  function runDecryption() {
    clearInterval(interval);
    
    interval = setInterval(() => {
      title.innerText = targetText
        .split("")
        .map((char, index) => {
          if (char === " ") return " ";
          if (index < iterations) {
            return targetText[index];
          }
          return chars[Math.floor(Math.random() * chars.length)];
        })
        .join("");

      if (iterations >= targetText.length) {
        clearInterval(interval);
      }
      
      iterations += 1 / 3;
    }, 30);
  }

  // Trigger once on load and repeat on hover
  runDecryption();
  title.addEventListener("mouseenter", () => {
    iterations = 0;
    runDecryption();
  });
}

/* --- Interactive TUI Widgets --- */
function initInteractiveWidgets() {
  // 1. MCQ Selector Mockup
  const mcqOptions = document.querySelectorAll(".component-demo .term-option");
  mcqOptions.forEach(opt => {
    opt.addEventListener("click", () => {
      // Clear other selected/hover classes in this mockup to show interaction
      mcqOptions.forEach(o => {
        o.classList.remove("selected-active");
        o.classList.remove("active-hover");
      });
      
      // Update prefix index symbol dynamically
      mcqOptions.forEach(o => {
        const prefix = o.querySelector(".opt-prefix");
        if (o.classList.contains("success-active")) prefix.innerText = "[✓]";
        else if (o.classList.contains("wrong-active") || o.classList.contains("error-active")) prefix.innerText = "[✗]";
        else prefix.innerText = "[ ]";
      });

      // Mark clicked as selected
      opt.classList.add("selected-active");
      opt.querySelector(".opt-prefix").innerText = "[●]";
    });
  });

  // 2. Bug Spotter Mockup
  const bugLines = document.querySelectorAll(".bug-code-lines .bug-line");
  bugLines.forEach(line => {
    line.addEventListener("click", () => {
      // Toggle flagged state
      line.classList.toggle("bug-flagged");
      
      const tag = line.querySelector(".line-tag");
      if (line.classList.contains("bug-flagged")) {
        tag.className = "line-tag flagged";
        tag.innerText = "BUG SPOTTED";
      } else {
        tag.className = "line-tag";
        tag.innerText = line.dataset.line === "2" ? "HOVER" : "";
      }
    });
  });

  // 3. Code Ordering Mockup (Drag & Drop)
  const orderingContainer = document.querySelector(".ordering-container");
  if (orderingContainer) {
    let dragSrcEl = null;

    function handleDragStart(e) {
      this.style.opacity = "0.4";
      dragSrcEl = this;
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/html", this.innerHTML);
    }

    function handleDragOver(e) {
      if (e.preventDefault) {
        e.preventDefault();
      }
      e.dataTransfer.dropEffect = "move";
      return false;
    }

    function handleDragEnter(e) {
      this.classList.add("over");
    }

    function handleDragLeave(e) {
      this.classList.remove("over");
    }

    function handleDrop(e) {
      if (e.stopPropagation) {
        e.stopPropagation();
      }
      
      if (dragSrcEl !== this) {
        dragSrcEl.innerHTML = this.innerHTML;
        this.innerHTML = e.dataTransfer.getData("text/html");
        
        // Re-read datasets to sync visual indicators
        updateOrderingIndexes();
      }
      return false;
    }

    function handleDragEnd(e) {
      this.style.opacity = "1.0";
      const items = orderingContainer.querySelectorAll(".order-item");
      items.forEach(item => {
        item.classList.remove("over");
      });
    }

    function updateOrderingIndexes() {
      const items = orderingContainer.querySelectorAll(".order-item");
      items.forEach((item, index) => {
        // Find position index indicator
        const posIndicator = item.querySelector(".order-pos");
        if (posIndicator) {
          posIndicator.innerText = index;
        }
      });
    }

    function setupDragAndDrop() {
      const items = orderingContainer.querySelectorAll(".order-item");
      items.forEach(item => {
        item.addEventListener("dragstart", handleDragStart, false);
        item.addEventListener("dragenter", handleDragEnter, false);
        item.addEventListener("dragover", handleDragOver, false);
        item.addEventListener("dragleave", handleDragLeave, false);
        item.addEventListener("drop", handleDrop, false);
        item.addEventListener("dragend", handleDragEnd, false);
      });
    }

    setupDragAndDrop();
  }
}

/* --- Decryption Splash Screen Simulation --- */
function initSplashSimulation() {
  const progressBar = document.getElementById("progress-bar");
  const progressVal = document.getElementById("progress-val");
  const decryptLabel = document.getElementById("decrypt-label");
  const matrixGlyphs = document.querySelector(".matrix-effect");

  if (!progressBar || !progressVal) return;

  const glyphs = "ΔΨΩΘΦξζλπσ10_#*@$";
  let progress = 64;

  // Decryption scramble effect on label
  setInterval(() => {
    if (matrixGlyphs) {
      matrixGlyphs.innerText = Array(10)
        .fill(0)
        .map(() => glyphs[Math.floor(Math.random() * glyphs.length)])
        .join("");
    }
  }, 150);

  // Periodic progress loop
  setInterval(() => {
    progress += Math.floor(Math.random() * 3) + 1;
    if (progress > 100) {
      progress = 0;
    }
    
    progressBar.style.width = `${progress}%`;
    progressVal.innerText = progress;

    // Simulate decrypting label
    if (progress === 100) {
      decryptLabel.innerText = "PROJECT ATHENA";
    } else if (progress % 10 === 0) {
      decryptLabel.innerText = "PROJECT ATHENA"
        .split("")
        .map(c => Math.random() > 0.4 ? c : glyphs[Math.floor(Math.random() * glyphs.length)])
        .join("");
    }
  }, 800);
}

/* --- Playground Interactive Widgets --- */
function initPlayground() {
  const options = document.querySelectorAll(".play-option");
  const feedback = document.getElementById("play-feedback");
  const fbStatus = feedback?.querySelector(".feedback-status");
  const fbDesc = feedback?.querySelector(".feedback-desc");

  const correctBtn = document.getElementById("btn-trigger-correct");
  const wrongBtn = document.getElementById("btn-trigger-wrong");
  const resetBtn = document.getElementById("btn-trigger-reset");

  let selectedIndex = null;

  options.forEach(opt => {
    opt.addEventListener("click", () => {
      options.forEach(o => {
        o.classList.remove("selected-active", "success-active", "error-active");
        o.querySelector(".opt-prefix").innerText = "[ ]";
      });

      opt.classList.add("selected-active");
      opt.querySelector(".opt-prefix").innerText = "[●]";
      selectedIndex = parseInt(opt.dataset.idx);

      // Hide feedback on selection change
      feedback?.classList.add("hidden");
    });
  });

  correctBtn?.addEventListener("click", () => {
    // Correct option index is 1 (11, 10 due to postfix increment behavior)
    options.forEach((o, i) => {
      o.classList.remove("selected-active", "success-active", "error-active");
      if (i === 1) {
        o.classList.add("success-active");
        o.querySelector(".opt-prefix").innerText = "[✓]";
      } else {
        o.querySelector(".opt-prefix").innerText = "[ ]";
      }
    });

    if (feedback && fbStatus && fbDesc) {
      feedback.classList.remove("hidden");
      fbStatus.className = "feedback-status correct-txt";
      fbStatus.innerText = "✓ CORRECT ANSWER (Earned: +50 XP)";
      fbDesc.innerText = "Post-increment expression x++ returns the value first (y = 10) and then increments it. So y is 10, but on the next line, x is 11.";
    }
  });

  wrongBtn?.addEventListener("click", () => {
    // Trigger incorrect state on currently selected, or option 0 if none selected
    let targetIdx = selectedIndex !== null ? selectedIndex : 0;
    
    // Correct is index 1, so if user picked 1, we force trigger wrong on index 0
    if (targetIdx === 1) targetIdx = 0;

    options.forEach((o, i) => {
      o.classList.remove("selected-active", "success-active", "error-active");
      if (i === targetIdx) {
        o.classList.add("error-active");
        o.querySelector(".opt-prefix").innerText = "[✗]";
      } else if (i === 1) {
        o.classList.add("success-active"); // Highlight correct in green
        o.querySelector(".opt-prefix").innerText = "[✓]";
      } else {
        o.querySelector(".opt-prefix").innerText = "[ ]";
      }
    });

    if (feedback && fbStatus && fbDesc) {
      feedback.classList.remove("hidden");
      fbStatus.className = "feedback-status wrong-txt";
      fbStatus.innerText = "✗ INCORRECT ANSWER (Earned: 0 XP)";
      fbDesc.innerText = "The correct output is '11, 10'. The value of x starts at 10. x++ assigns 10 to y, then x increments to 11.";
    }
  });

  resetBtn?.addEventListener("click", () => {
    selectedIndex = null;
    options.forEach(o => {
      o.classList.remove("selected-active", "success-active", "error-active");
      o.querySelector(".opt-prefix").innerText = "[ ]";
    });
    feedback?.classList.add("hidden");
  });
}

/* --- Scroll Spy for Active Navigation Links --- */
function initScrollSpy() {
  const sections = document.querySelectorAll("section");
  const navItems = document.querySelectorAll(".nav-item");

  window.addEventListener("scroll", () => {
    let currentSectionId = "";
    
    sections.forEach(section => {
      const sectionTop = section.offsetTop;
      const sectionHeight = section.clientHeight;
      
      // Check if user has scrolled past section threshold
      if (window.scrollY >= sectionTop - 150) {
        currentSectionId = section.getAttribute("id");
      }
    });

    if (currentSectionId) {
      navItems.forEach(item => {
        item.classList.remove("active");
        if (item.getAttribute("href") === `#${currentSectionId}`) {
          item.classList.add("active");
        }
      });
    }
  });
}
