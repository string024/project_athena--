from textual.app import App, ComposeResult
from textual.screen import Screen
from textual.widgets import Static, ProgressBar
from textual.containers import Center, Middle

class TestApp(App):
    CSS = """
    Screen {
        align: center middle;
    }
    #loading_bar {
        width: 60;
        margin: 1 auto;
    }
    """
    def compose(self) -> ComposeResult:
        yield Static("TITLE", id="title")
        yield ProgressBar(total=100, id="loading_bar")

if __name__ == "__main__":
    app = TestApp()
    app.run()
