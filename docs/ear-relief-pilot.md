# Original ear relief pilot

The former lateral head bump is replaced by an anatomically located tilted
oval helix, inner bowl (concha), inner ridge, front tragus and lobe relief.
A signed, localized surface displacement preserves the original continuous
head atlas, without new external geometry assets or dependencies. This
is still a surface-relief approximation, not a separate shaped pinna
with an open ear canal or fully refined cartilage.

![Neutral head and ear diagnostic closeups](evidence/ear-relief-pilot.png)

These independent GLB-derived renders show visible ear detail and make
remaining limitations apparent: scalp-cut edges are coarse and overlap
the upper ear in some views, and eyelids and lips need further refinement.
A test-first regression now verifies both ear rims project beyond the
recessed concha, on both sides. All original topology/morph tests remain
passing; lib.rs coverage is 178/178 production lines and 4/4 reported
branch outcomes. Reproduce the closeups with
`python3 graphics/validation/render_diagnostic.py <directory> --ears`
using a neutral character GLB named neutral.glb.
