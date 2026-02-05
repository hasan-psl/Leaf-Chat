// Theme Menu logic for Leaf-Chat
window.addEventListener("DOMContentLoaded", () => {
  const menu = document.getElementById("settings-menu");
  const btn = document.getElementById("settings-btn");
  const themeBtns = document.querySelectorAll(".theme-select");
  let menuShown = false;

  function setTheme(theme) {
    document.body.classList.remove("theme-light", "theme-dark", "theme-transparent");
    document.body.classList.add(`theme-${theme}`);
    localStorage.setItem("leafchat-theme", theme);
  }

  btn.addEventListener("click", () => {
    menuShown = !menuShown;
    menu.style.display = menuShown ? "block" : "none";
  });

  document.addEventListener("click", (e) => {
    if (!menu.contains(e.target) && e.target !== btn && menuShown) {
      menu.style.display = "none";
      menuShown = false;
    }
  });

  themeBtns.forEach((b) => {
    b.addEventListener("click", (e) => {
      setTheme(b.dataset.theme);
    });
  });

  // Initial theme
  let presetTheme = localStorage.getItem("leafchat-theme") || "light";
  setTheme(presetTheme);
});
