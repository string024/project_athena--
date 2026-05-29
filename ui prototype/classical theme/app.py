from textual import events
from textual.app import App
from screens import SplashScreen

class AthenaApp(App):
    CSS_PATH = "theme.tcss"
    
    # Block at the absolute top app level
    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()
    
    def on_mount(self) -> None:
        self.push_screen(SplashScreen())

if __name__ == "__main__":
    app = AthenaApp()
    app.run()
