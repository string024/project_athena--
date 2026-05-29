from textual.app import App, ComposeResult
from textual.screen import Screen
from textual.widgets import Static, ProgressBar
from textual.containers import Vertical, Center

class TestApp(App):
    CSS = """
    Screen {
        align: center middle;
    }
    #loading_bar {
        width: 60;
    }
    """
    def compose(self) -> ComposeResult:
        yield Static("⚔️ PROJECT ATHENA (η) ⚔️")
        yield ProgressBar(total=100, show_eta=False, show_percentage=False, id="loading_bar")

if __name__ == "__main__":
    app = TestApp()
    print("Testing centering. Textual version:", __import__('textual').__version__)
