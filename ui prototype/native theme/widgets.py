import random
from textual import events
from textual.widgets import ListView, ListItem, Static

class KeyboardListView(ListView):
    """ListView that ruthlessly ignores all mouse/trackpad events."""
    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()

class ShufflingIndicator(Static):
    """A static label that constantly shuffles between symbols when parent is highlighted."""
    SYMBOLS = [">", "α", "η", "ζ", "ξ", "σ", "ψ"]

    def on_mount(self) -> None:
        self.set_interval(0.05, self.shuffle_symbol)

    def shuffle_symbol(self) -> None:
        if self.parent and getattr(self.parent, "highlighted", False):
            self.update(random.choice(self.SYMBOLS))
        else:
            self.update(">")

class NoMouseListItem(ListItem):
    """ListItem that completely ignores all mouse/trackpad events,
    and automatically prefixes a dynamic selector indicator."""
    def __init__(self, *children, **kwargs) -> None:
        super().__init__(**kwargs)
        self._initial_children = list(children)

    def compose(self):
        yield ShufflingIndicator(classes="menu_indicator")
        yield from self._initial_children

    def on_mouse_down(self, event: events.MouseDown): event.stop()
    def on_mouse_up(self, event: events.MouseUp): event.stop()
    def on_mouse_scroll_up(self, event: events.MouseScrollUp): event.stop()
    def on_mouse_scroll_down(self, event: events.MouseScrollDown): event.stop()
    def on_click(self, event: events.Click): event.stop()
