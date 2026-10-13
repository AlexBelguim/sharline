"""Re-render every range-map diagram: The Yard's from layout_data.py, the fjord range's from fjord_layout.py.
Run:  python make_all.py"""
import draw_site_layout
import draw_aimlab
import draw_range_lanes
import draw_course
import draw_fjord_layout

for mod in (draw_site_layout, draw_aimlab, draw_range_lanes, draw_course, draw_fjord_layout):
    mod.main()
