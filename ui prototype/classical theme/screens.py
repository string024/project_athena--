import random
from textual import events
from textual.app import ComposeResult
from textual.screen import Screen
from textual.widgets import Static, Label, ListView
from textual.containers import Vertical, Center

from widgets import KeyboardListView, NoMouseListItem

# ── Sample question data (2-3 per language per topic) ──────────────────────
SAMPLE_QUESTIONS = {
    "cpp": {
        "pointers": [
            {
                "q": "What does the `*` operator do when applied to a pointer?",
                "opts": ["a  Dereferences the pointer", "b  Multiplies two numbers", "c  Declares a reference", "d  Creates a new pointer"],
                "answer": "a",
            },
            {
                "q": "What is a dangling pointer?",
                "opts": ["a  A pointer to valid memory", "b  A pointer to freed/invalid memory", "c  A null pointer", "d  A pointer to a function"],
                "answer": "b",
            },
        ],
        "raii": [
            {
                "q": "What does RAII stand for?",
                "opts": ["a  Resource Acquisition Is Initialization", "b  Run And Initialize Immediately", "c  Reference Allocation In Instances", "d  Recursive Abstract Interface Implementation"],
                "answer": "a",
            },
            {
                "q": "When is an RAII object's destructor called?",
                "opts": ["a  When explicitly deleted", "b  When it goes out of scope", "c  At program exit only", "d  When garbage collected"],
                "answer": "b",
            },
        ],
    },
    "javascript": {
        "closures": [
            {
                "q": "What is a closure in JavaScript?",
                "opts": ["a  A function that retains access to its outer scope's variables", "b  A way to close a browser window", "c  A method to end a loop", "d  A type of error handler"],
                "answer": "a",
            },
            {
                "q": "Which keyword is NOT used to declare variables in closures?",
                "opts": ["a  let", "b  const", "c  var", "d  define"],
                "answer": "d",
            },
        ],
        "promises": [
            {
                "q": "What state is a Promise in when first created?",
                "opts": ["a  Fulfilled", "b  Rejected", "c  Pending", "d  Settled"],
                "answer": "c",
            },
            {
                "q": "Which method handles a rejected Promise?",
                "opts": ["a  .then()", "b  .catch()", "c  .finally()", "d  .resolve()"],
                "answer": "b",
            },
        ],
    },
    "python": {
        "comprehensions": [
            {
                "q": "What does `[x*2 for x in range(3)]` return?",
                "opts": ["a  [0, 2, 4]", "b  [2, 4, 6]", "c  [1, 2, 3]", "d  [0, 1, 2]"],
                "answer": "a",
            },
            {
                "q": "Which is a valid dict comprehension?",
                "opts": ["a  {k: v for k, v in items}", "b  [k: v for k, v in items]", "c  (k: v for k, v in items)", "d  {k, v for k, v in items}"],
                "answer": "a",
            },
        ],
        "decorators": [
            {
                "q": "What symbol is used to apply a decorator in Python?",
                "opts": ["a  #", "b  @", "c  $", "d  &"],
                "answer": "b",
            },
            {
                "q": "A decorator is essentially a function that takes a function and returns:",
                "opts": ["a  A string", "b  A class", "c  A function", "d  A module"],
                "answer": "c",
            },
        ],
    },
    "rust": {
        "ownership": [
            {
                "q": "How many owners can a value have at a time in Rust?",
                "opts": ["a  Unlimited", "b  Two", "c  One", "d  Zero"],
                "answer": "c",
            },
            {
                "q": "What happens when the owner of a value goes out of scope?",
                "opts": ["a  Nothing", "b  The value is dropped", "c  The value is copied", "d  A reference is created"],
                "answer": "b",
            },
        ],
        "traits": [
            {
                "q": "What is a trait in Rust?",
                "opts": ["a  A type of variable", "b  A shared behavior definition", "c  A memory allocator", "d  A loop construct"],
                "answer": "b",
            },
            {
                "q": "Which keyword is used to implement a trait for a type?",
                "opts": ["a  use", "b  mod", "c  impl", "d  fn"],
                "answer": "c",
            },
        ],
    },
}

LANG_TOPICS = {
    "cpp": ["pointers", "raii"],
    "javascript": ["closures", "promises"],
    "python": ["comprehensions", "decorators"],
    "rust": ["ownership", "traits"],
}

LANG_DISPLAY = {
    "cpp":        ("C++",        "#5f8a9e"),
    "javascript": ("JavaScript", "#c7a35c"),
    "python":     ("Python",     "#708a68"),
    "rust":       ("Rust",       "#b85c47"),
}

LANG_ORDER = ["cpp", "javascript", "python", "rust"]


class BaseScreen(Screen):
    """Base screen providing standard bindings and custom footer."""
    BINDINGS = [
        ("q", "app.quit", "Quit"),
        ("escape", "go_back", "Back"),
        ("j", "cursor_down", "Navigate"),
        ("k", "cursor_up", "Navigate"),
        ("enter", "select", "Select"),
    ]

    # Block at the screen level
    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()

    def action_go_back(self):
        if len(self.app.screen_stack) > 2:
            self.app.pop_screen()

    def compose_footer(self) -> ComposeResult:
        if isinstance(self, QuestionScreen):
            yield Static("[#5f8a9e][a/b/c/d][/] [#5c564d]Select[/]  [#5f8a9e][Esc][/] [#5c564d]Back[/]", classes="custom_footer")
        elif isinstance(self, (LanguageSelectionScreen, TopicSelectionScreen)):
            yield Static("[#5f8a9e][j/k][/] [#5c564d]Navigate[/]  [#5f8a9e][Enter][/] [#5c564d]Select[/]  [#5f8a9e][Esc][/] [#5c564d]Back[/]", classes="custom_footer")
        elif isinstance(self, MainMenuScreen):
            yield Static("[#5f8a9e][j/k][/] [#5c564d]Navigate[/]  [#5f8a9e][Enter][/] [#5c564d]Select[/]  [#5f8a9e][q][/] [#5c564d]Quit[/]", classes="custom_footer")
        else:
            yield Static("[#5f8a9e][Esc][/] [#5c564d]Back to Menu[/]", classes="custom_footer")

class SplashScreen(Screen):
    BAR_WIDTH = 40  # character width of the progress bar
    BINDINGS = [
        ("space", "toggle_pause", "Pause/Resume"),
    ]

    def compose(self) -> ComposeResult:
        yield Static(self._render_shuffled_title(0.0), id="title")
        yield Static("α · C++  ◈  β · JavaScript  ◈  γ · Python  ◈  δ · Rust", id="subtitle")
        yield Static(self._render_bar(0), id="loading_bar")
        yield Static("[Space] Pause", id="pause_hint")

    def _render_shuffled_title(self, progress: float) -> str:
        target = "./project_athena(η)"
        # Greek base padded to match length 19
        greek_base = "πρότζεκτ αθηνα (η) "
        greek_chars = ["π", "ρ", "ό", "τ", "ζ", "ε", "κ", "τ", "α", "θ", "η", "ν", "α"]
        
        result = []
        # Speed up decryption so it fully locks at 50% progress (~0.8s)
        scaled_progress = min(100.0, (progress / 50.0) * 100.0)
        locked_count = int((scaled_progress / 100) * len(target))
        
        for i in range(len(target)):
            if i < locked_count:
                # Decrypted character: bright marble white
                result.append(f"[bold #e8e5df]{target[i]}[/]")
            else:
                # Shuffling/undecrypted character: chooses between Greek source or a random Greek char
                if progress == 0.0:
                    char = greek_base[i]
                else:
                    char = random.choice([greek_base[i], random.choice(greek_chars)])
                # Styled in Aegean Blue
                result.append(f"[#5f8a9e]{char}[/]")
                
        return "".join(result)

    def _render_bar(self, progress: float) -> str:
        filled = int(self.BAR_WIDTH * progress / 100)
        empty = self.BAR_WIDTH - filled

        if filled == 0:
            return f"[#5c564d]{'━' * self.BAR_WIDTH}[/]"

        # Neoclassical Greek/Bronze glow
        if filled >= 4:
            body = f"[#5f8a9e]{'━' * (filled - 4)}[/]"
            glow_gradient = (
                f"[#8c8170]━[/]"     # bronze
                f"[#c7a35c]━[/]"     # gold
                f"[#e8e5df]━[/]"     # marble
                f"[bold #f5f3f0]━[/]" # white tip
            )
        elif filled >= 1:
            body = ""
            chars = ""
            tip_colors = ["#5f8a9e", "#8c8170", "#c7a35c", "#f5f3f0"]
            start = 4 - filled
            for i in range(filled):
                c = tip_colors[start + i]
                prefix = "bold " if i == filled - 1 else ""
                chars += f"[{prefix}{c}]━[/]"
            glow_gradient = chars

        # Dim glow bleed into the empty section
        if empty >= 2:
            glow_bleed = f"[#8c8170]━[/][#5c564d]━[/]"
            empty_rest = f"[#2b2824]{'━' * (empty - 2)}[/]"
        elif empty == 1:
            glow_bleed = f"[#8c8170]━[/]"
            empty_rest = ""
        else:
            glow_bleed = ""
            empty_rest = ""

        return f"{body}{glow_gradient}{glow_bleed}{empty_rest}"

    def on_mount(self) -> None:
        self._progress = 0.0
        self._paused = False
        self.progress_timer = self.set_interval(0.05, self.advance_progress)

    def action_toggle_pause(self) -> None:
        self._paused = not self._paused
        hint = self.query_one("#pause_hint", Static)
        if self._paused:
            self.progress_timer.pause()
            hint.update("[Space] Resume")
        else:
            self.progress_timer.resume()
            hint.update("[Space] Pause")

    def advance_progress(self) -> None:
        self._progress += 100 / 32  # 1.6s total (32 steps × 0.05s)
        if self._progress > 100:
            self._progress = 100
        
        self.query_one("#title", Static).update(self._render_shuffled_title(self._progress))
        self.query_one("#loading_bar", Static).update(self._render_bar(self._progress))
        
        if self._progress >= 100:
            self.progress_timer.stop()
            self.app.switch_screen(MainMenuScreen())

class MainMenuScreen(BaseScreen):
    BINDINGS = [
        ("q", "app.quit", "Quit"),
        ("j", "cursor_down", "Navigate Down"),
        ("k", "cursor_up", "Navigate Up"),
        ("enter", "select", "Select"),
    ]

    def compose(self) -> ComposeResult:
        with Vertical(id="main_menu_container"):
            with Center():
                menu_box = Vertical(classes="box", id="menu_box")
                menu_box.border_title = " ATHENA "
                with menu_box:
                    yield KeyboardListView(
                        NoMouseListItem(Label("[#5f8a9e]λ[/] [#5f8a9e]Quick Play[/]"), id="play"),
                        NoMouseListItem(Label("[#708a68]Σ[/] [#708a68]Stats & Profile[/]"), id="stats"),
                        NoMouseListItem(Label("[#c7a35c]Φ[/] [#c7a35c]Settings[/]"), id="settings"),
                        NoMouseListItem(Label("[#b85c47]Ω[/] [#b85c47]Reset Profile[/]"), id="reset"),
                        NoMouseListItem(Label("[#5c564d]✖[/] [#5c564d]Quit[/]"), id="quit"),
                    )
        yield from self.compose_footer()

    def on_list_view_selected(self, event: ListView.Selected):
        selected_id = event.item.id
        if selected_id == "play":
            self.app.push_screen(LanguageSelectionScreen())
        elif selected_id == "stats":
            self.app.push_screen(StatsScreen())
        elif selected_id == "settings":
            self.app.push_screen(SettingsScreen())
        elif selected_id == "quit":
            self.app.exit()

class SettingsScreen(BaseScreen):
    def compose(self) -> ComposeResult:
        with Vertical(id="settings_container"):
            with Center():
                settings_box = Vertical(classes="box", id="settings_box")
                settings_box.border_title = " Settings "
                with settings_box:
                    yield KeyboardListView(
                        NoMouseListItem(Label("◈ Theme            ‹  classical_theme  ›")),
                        NoMouseListItem(Label("  Session Length   ‹       10          ›")),
                        NoMouseListItem(Label("[#5c564d]  ─────────────────────────────────────────────────[/]")),
                        NoMouseListItem(Label("  [#8a847c]Edit Profile[/]  [#5c564d](coming soon)[/]")),
                    )
        yield from self.compose_footer()

class StatsScreen(BaseScreen):
    def compose(self) -> ComposeResult:
        # Wider, rounded, and mathematically aligned stats table
        # Column widths: Language=14, Level=9, XP=9, Topics=10, Accuracy=12
        D = "[#5c564d]"  # Dim border color
        R = "[/]"        # Reset style
        H = "[#5f8a9e]"  # Header label color

        border_top = f"{D}╭──────────────┬─────────┬─────────┬───────────────┬─────────────┬────────────╮{R}"
        header     = f"{D}│{R}{H} Language     {R}{D}│{R}{H}  Level  {R}{D}│{R}{H}   XP    {R}{D}│{R}{H} Unique Topics {R}{D}│{R}{H}  Questions  {R}{D}│{R}{H}  Accuracy  {R}{D}│{R}"
        border_mid = f"{D}├──────────────┼─────────┼─────────┼───────────────┼─────────────┼────────────┤{R}"
        
        rows = [
            f"{D}│{R}[#708a68] Python       {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#c7a35c]   882   {R}{D}│{R}[#e8e5df]       3       {R}{D}│{R}[#e8e5df]      9      {R}{D}│{R}[#708a68]   77.8%    {R}{D}│{R}",
            f"{D}│{R}[#c7a35c] JavaScript   {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#e8e5df]       0       {R}{D}│{R}[#e8e5df]      0      {R}{D}│{R}[#5c564d]     --     {R}{D}│{R}",
            f"{D}│{R}[#5f8a9e] C++          {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#e8e5df]       0       {R}{D}│{R}[#e8e5df]      0      {R}{D}│{R}[#5c564d]     --     {R}{D}│{R}",
            f"{D}│{R}[#b85c47] Rust         {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#c7a35c]    0    {R}{D}│{R}[#e8e5df]       0       {R}{D}│{R}[#e8e5df]      0      {R}{D}│{R}[#5c564d]     --     {R}{D}│{R}",
        ]
        
        border_bot = f"{D}╰──────────────┴─────────┴─────────┴───────────────┴─────────────┴────────────╯{R}"

        table = "\n".join([border_top, header, border_mid] + rows + [border_bot])

        with Vertical(id="stats_container"):
            with Center():
                stats_box = Vertical(id="stats_dashboard_box")
                stats_box.border_title = " Stats Dashboard "
                with stats_box:
                    with Center():
                        yield Static(table, id="stats_table")
                    yield Static(
                        "[#e8e5df]TOTAL XP:[/] [#c7a35c]882[/]    "
                        "[#e8e5df]STREAK:[/] [#c7a35c]1 DAY[/]    "
                        "[#e8e5df]ANSWERED:[/] [#e8e5df]9[/]    "
                        "[#e8e5df]ACCURACY:[/] [#708a68]77.8%[/]",
                        id="stats_summary"
                    )

        yield from self.compose_footer()


class LanguageSelectionScreen(BaseScreen):
    def compose(self) -> ComposeResult:
        with Vertical(id="lang_select_container"):
            with Center():
                lang_box = Vertical(classes="box", id="lang_select_box")
                lang_box.border_title = " Select Language "
                with lang_box:
                    yield KeyboardListView(
                        NoMouseListItem(Label("[#5f8a9e]α[/] [#5f8a9e]C++[/]            [#c7a35c]Lv.0[/]    0xp   7 questions"), id="lang_cpp"),
                        NoMouseListItem(Label("[#c7a35c]β[/] [#c7a35c]JavaScript[/]     [#c7a35c]Lv.0[/]    0xp   7 questions"), id="lang_javascript"),
                        NoMouseListItem(Label("[#708a68]γ[/] [#708a68]Python[/]         [#c7a35c]Lv.0[/]  882xp   7 questions"), id="lang_python"),
                        NoMouseListItem(Label("[#b85c47]δ[/] [#b85c47]Rust[/]           [#c7a35c]Lv.0[/]    0xp   9 questions"), id="lang_rust"),
                    )
        yield from self.compose_footer()
    
    def on_list_view_selected(self, event: ListView.Selected):
        item_id = event.item.id or ""
        lang_key = item_id.replace("lang_", "")
        if lang_key in LANG_TOPICS:
            self.app.push_screen(TopicSelectionScreen(lang_key))


class TopicSelectionScreen(BaseScreen):
    """Centered box listing available topics for the selected language."""

    def __init__(self, language: str) -> None:
        super().__init__()
        self.language = language

    def compose(self) -> ComposeResult:
        display_name, color = LANG_DISPLAY.get(self.language, (self.language, "#e8e5df"))
        topics = LANG_TOPICS.get(self.language, [])

        with Vertical(id="topic_select_container"):
            with Center():
                topic_box = Vertical(classes="box", id="topic_select_box")
                topic_box.border_title = f" {display_name} ─ Topics "
                with topic_box:
                    items = []
                    for topic in topics:
                        q_count = len(SAMPLE_QUESTIONS.get(self.language, {}).get(topic, []))
                        pretty = topic.replace("_", " ").title()
                        items.append(
                            NoMouseListItem(
                                Label(f"[{color}]◈[/] [{color}]{pretty:<20}[/]  [#5c564d]{q_count} questions[/]"),
                                id=f"topic_{topic}",
                            )
                        )
                    yield KeyboardListView(*items)
        yield from self.compose_footer()

    def on_list_view_selected(self, event: ListView.Selected):
        item_id = event.item.id or ""
        topic_key = item_id.replace("topic_", "")
        questions = SAMPLE_QUESTIONS.get(self.language, {}).get(topic_key, [])
        if questions:
            self.app.push_screen(QuestionScreen(self.language, topic_key, 0))


class QuestionScreen(BaseScreen):
    """Shows one question at a time. After answering, goes to the next question
    or pops back to the topic selection screen when done."""

    BINDINGS = BaseScreen.BINDINGS + [
        ("a", "select_a", "A"),
        ("b", "select_b", "B"),
        ("c", "select_c", "C"),
        ("d", "select_d", "D"),
    ]

    def __init__(self, language: str, topic: str, index: int) -> None:
        super().__init__()
        self.language = language
        self.topic = topic
        self.index = index
        self.questions = SAMPLE_QUESTIONS.get(language, {}).get(topic, [])
        self.answered = False

    def compose(self) -> ComposeResult:
        if self.index >= len(self.questions):
            # Safety fallback — shouldn't happen
            yield Static("No more questions.", id="q_text")
            yield from self.compose_footer()
            return

        q = self.questions[self.index]
        display_name, color = LANG_DISPLAY.get(self.language, (self.language, "#e8e5df"))
        pretty_topic = self.topic.replace("_", " ").title()
        total = len(self.questions)

        with Vertical(id="question_container"):
            with Center():
                q_box = Vertical(id="question_box")
                q_box.border_title = f" {display_name} ─ {pretty_topic} "
                with q_box:
                    # Header
                    yield Static(
                        f"[#5c564d]Inquiry {self.index + 1}/{total}[/]",
                        id="q_counter",
                    )
                    # Question text
                    yield Static(f"[#5f8a9e]Φ:[/] {q['q']}", id="q_text")
                    # Separator
                    yield Static("[#5c564d]────────────────────────────────────────────────────────[/]", id="q_divider")
                    # Options
                    for opt in q["opts"]:
                        yield Static(f"  {opt}", classes="option_row")
                    # Feedback area (hidden until answered)
                    yield Static("", id="q_feedback")
        yield from self.compose_footer()

    def _handle_answer(self, choice: str) -> None:
        if self.answered:
            return
        self.answered = True
        q = self.questions[self.index]
        correct = q["answer"]
        feedback_widget = self.query_one("#q_feedback", Static)

        if choice == correct:
            feedback_widget.update(f"\n  [#708a68]✓ Correct![/]  [#5c564d]Press any key to continue...[/]")
        else:
            correct_text = q["opts"][ord(correct) - ord("a")]
            feedback_widget.update(f"\n  [#b85c47]✗ Wrong.[/]  [#5c564d]Answer: {correct_text}[/]\n  [#5c564d]Press any key to continue...[/]")

    def on_key(self, event: events.Key) -> None:
        # If already answered, any key goes to next question or back
        if self.answered:
            next_idx = self.index + 1
            if next_idx < len(self.questions):
                self.app.switch_screen(QuestionScreen(self.language, self.topic, next_idx))
            else:
                # All questions done — pop back to topic selection
                self.app.pop_screen()
            return

    def action_select_a(self) -> None: self._handle_answer("a")
    def action_select_b(self) -> None: self._handle_answer("b")
    def action_select_c(self) -> None: self._handle_answer("c")
    def action_select_d(self) -> None: self._handle_answer("d")
