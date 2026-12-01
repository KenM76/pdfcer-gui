# `pdfcer-gui-base/settingspages/images`

## Item notes

### `fn mask_resample`

# The silence is unusually well established

ISO 32000-1 fixes the **geometry** and says nothing about the **filter**:
Table 145 has both images mapped to the unit square *"regardless of whether
the samples coincide individually"*, and §8.9.6.3 says the same for explicit
masks. The negatives were searched over the whole 756-page source —
`resample*` zero hits, `nearest neigh*` zero hits, `bilinear` three hits and
none image-related — and §8.9.5.3's note grants a reader *"any specific
implementation of interpolation that it wishes"*.

So the silence is real and sourced. The **answer** is still a guess, and the
note says so: `Nearest` is chosen because it is the only filter that cannot
invent an alpha value absent from the mask, which is good reasoning and is
nevertheless reasoning.

# One addition to the middle option's note

`BoxAverage` is not merely "smoother". It is the *right* answer when the
mask is at **higher** resolution than the base image, where reading one
sample per texel discards fifteen sixteenths of what the producer supplied.
That case decides the setting for anyone with a high-resolution mask and the
source's note did not mention it.

### `fn minify`

# The guess disclosure the old window omitted

`pdfcer-core` grades this default tier (d) as explicitly as it grades the
mask filter above, and the old note read as a confident recommendation with
no admission. Obligation 1 was unmet for this setting for the whole of its
shipped life — which is worth stating plainly, because the window's header
asserted the obligation was met for all of them.

# The observation that would change the default, named

The note does more than confess. `pdfcer-render`'s own source asserts *"most
production viewers smooth on minification regardless of `/Interpolate`"* —
and that assertion is **unverified**, which is precisely the shape of claim
the standing rule about claim-bearing copy targets. Moving a default onto it
would be churn dressed as research.

So the note says what has not been checked. A viewer-behaviour observation
filed to the empirical PDF notes would raise this from tier (d) to tier (c)
and, if confirmed, flip the default — and an operator or a future session
reading the window can now see that this is a piece of work somebody can do,
rather than a settled answer.

## The size limits

`limits` binds the engine's image-decode memory budget (`max_image_memory`,
`auto` = half physical memory) and operator pixel cap (`max_image_pixels`,
`off` = memory alone decides). Both are text fields parsed through the
engine's own `parse_image_memory` / `parse_pixel_cap`, so the window accepts
exactly what the settings file does. They are titled by the symptom — a
picture missing from the page — because that is what sends the operator here;
the status bar's over-limit finding names the figure a picture needed.
