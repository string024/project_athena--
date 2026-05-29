from textual import events
from textual.widgets import ListView, ListItem

class KeyboardListView(ListView):
    """ListView that ruthlessly ignores all mouse/trackpad events."""
    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()

class NoMouseListItem(ListItem):
    """ListItem that completely ignores all mouse/trackpad events."""
    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()
