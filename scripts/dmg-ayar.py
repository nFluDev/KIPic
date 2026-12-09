# dmgbuild ayarı (scripts/dmg.sh çağırır). Finder/AppleScript gerekmez: pencere düzeni .DS_Store'a yazılır.
import os

app = os.environ["KIPIC_APP"]
background = os.environ["KIPIC_BG"]
icon = os.environ["KIPIC_ICON"]

format = "UDZO"
filesystem = "HFS+"
volume_name = "KIPic"
badge_icon = icon
files = [app]
symlinks = {"Applications": "/Applications"}
background = background  # çok çözünürlüklü TIFF
window_rect = ((200, 140), (540, 340))
icon_size = 112
text_size = 13
icon_locations = {"KIPic.app": (150, 160), "Applications": (390, 160)}
default_view = "icon-view"
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False
arrange_by = None
label_pos = "bottom"
