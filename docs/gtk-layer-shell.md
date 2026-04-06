  ------------------------------------------------------------------------------------------------------------------------------- ----------------------------------------------------------------------------------- ------------------------------------------------------------------------------------------ ---------------------------------------------------------------------------------------------- -----------------------------------------------------------------------------------------------------------------
  [Top](#){.shortcut}[  [\|]{.dim}  [Description](#gtk4-layer-shell-GTK4-Layer-Shell.description){.shortcut}]{#nav_description}   [![Home](home.png){width="16" height="16" border="0"}](index.html){accesskey="h"}   [![Up](up.png){width="16" height="16" border="0"}](gtk4-layer-shell.html){accesskey="u"}   [![Prev](left.png){width="16" height="16" border="0"}](gtk4-layer-shell.html){accesskey="p"}   [![Next](right.png){width="16" height="16" border="0"}](gtk4-layer-shell-GTK4-Session-Lock.html){accesskey="n"}
  ------------------------------------------------------------------------------------------------------------------------------- ----------------------------------------------------------------------------------- ------------------------------------------------------------------------------------------ ---------------------------------------------------------------------------------------------- -----------------------------------------------------------------------------------------------------------------

::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::: refentry
[]{#gtk4-layer-shell-GTK4-Layer-Shell}

::: titlepage
:::

::: refnamediv
+-----------------------------------------------------------------------------------------+----------------------------------:+
| ## [[]{#gtk4-layer-shell-GTK4-Layer-Shell.top_of_page}GTK4 Layer Shell]{.refentrytitle} |                                   |
|                                                                                         |                                   |
| GTK4 Layer Shell --- GTK4 support for the Layer Shell Wayland protocol                  |                                   |
+-----------------------------------------------------------------------------------------+-----------------------------------+
:::

:::: refsect1
[]{#gtk4-layer-shell-GTK4-Layer-Shell.functions}

## Functions

::: informaltable
  ------------------------------------------------------------------------------------------------------------------------------------------------------- -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  [guint]{.returnvalue}                                                                                                                                   [gtk_layer_get_major_version](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-major-version "gtk_layer_get_major_version ()"){.link} [()]{.c_punctuation}
  [guint]{.returnvalue}                                                                                                                                   [gtk_layer_get_minor_version](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-minor-version "gtk_layer_get_minor_version ()"){.link} [()]{.c_punctuation}
  [guint]{.returnvalue}                                                                                                                                   [gtk_layer_get_micro_version](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-micro-version "gtk_layer_get_micro_version ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_is_supported](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-is-supported "gtk_layer_is_supported ()"){.link} [()]{.c_punctuation}
  [guint]{.returnvalue}                                                                                                                                   [gtk_layer_get_protocol_version](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-protocol-version "gtk_layer_get_protocol_version ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_init_for_window](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-init-for-window "gtk_layer_init_for_window ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_is_layer_window](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-is-layer-window "gtk_layer_is_layer_window ()"){.link} [()]{.c_punctuation}
  struct [zwlr_layer_surface_v1]{.returnvalue} \*                                                                                                         [gtk_layer_get_zwlr_layer_surface_v1](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-zwlr-layer-surface-v1 "gtk_layer_get_zwlr_layer_surface_v1 ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_namespace](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-namespace "gtk_layer_set_namespace ()"){.link} [()]{.c_punctuation}
  const [char]{.returnvalue} \*                                                                                                                           [gtk_layer_get_namespace](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-namespace "gtk_layer_get_namespace ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_layer](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-layer "gtk_layer_set_layer ()"){.link} [()]{.c_punctuation}
  [[GtkLayerShellLayer]{.returnvalue}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellLayer "enum GtkLayerShellLayer"){.link}                        [gtk_layer_get_layer](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-layer "gtk_layer_get_layer ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_monitor](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-monitor "gtk_layer_set_monitor ()"){.link} [()]{.c_punctuation}
  [GdkMonitor]{.returnvalue} \*                                                                                                                           [gtk_layer_get_monitor](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-monitor "gtk_layer_get_monitor ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_anchor](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-anchor "gtk_layer_set_anchor ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_get_anchor](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-anchor "gtk_layer_get_anchor ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_margin](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-margin "gtk_layer_set_margin ()"){.link} [()]{.c_punctuation}
  [int]{.returnvalue}                                                                                                                                     [gtk_layer_get_margin](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-margin "gtk_layer_get_margin ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_exclusive_zone](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-exclusive-zone "gtk_layer_set_exclusive_zone ()"){.link} [()]{.c_punctuation}
  [int]{.returnvalue}                                                                                                                                     [gtk_layer_get_exclusive_zone](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-exclusive-zone "gtk_layer_get_exclusive_zone ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_auto_exclusive_zone_enable](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-auto-exclusive-zone-enable "gtk_layer_auto_exclusive_zone_enable ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_auto_exclusive_zone_is_enabled](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-auto-exclusive-zone-is-enabled "gtk_layer_auto_exclusive_zone_is_enabled ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_exclusive_edge_enabled](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-exclusive-edge-enabled "gtk_layer_set_exclusive_edge_enabled ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_get_exclusive_edge_enabled](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-exclusive-edge-enabled "gtk_layer_get_exclusive_edge_enabled ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_keyboard_mode](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-keyboard-mode "gtk_layer_set_keyboard_mode ()"){.link} [()]{.c_punctuation}
  [[GtkLayerShellKeyboardMode]{.returnvalue}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellKeyboardMode "enum GtkLayerShellKeyboardMode"){.link}   [gtk_layer_get_keyboard_mode](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-keyboard-mode "gtk_layer_get_keyboard_mode ()"){.link} [()]{.c_punctuation}
  [void]{.returnvalue}                                                                                                                                    [gtk_layer_set_respect_close](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-respect-close "gtk_layer_set_respect_close ()"){.link} [()]{.c_punctuation}
  [gboolean]{.returnvalue}                                                                                                                                [gtk_layer_get_respect_close](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-get-respect-close "gtk_layer_get_respect_close ()"){.link} [()]{.c_punctuation}
  ------------------------------------------------------------------------------------------------------------------------------------------------------- -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
:::
::::

:::: refsect1
[]{#gtk4-layer-shell-GTK4-Layer-Shell.other}

## Types and Values

::: informaltable
  --------- ---------------------------------------------------------------------------------------------------------------------------------------
  #define   [GTK4_LAYER_SHELL_EXPORT](gtk4-layer-shell-GTK4-Layer-Shell.html#GTK4-LAYER-SHELL-EXPORT:CAPS "GTK4_LAYER_SHELL_EXPORT"){.link}
  enum      [GtkLayerShellLayer](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellLayer "enum GtkLayerShellLayer"){.link}
  enum      [GtkLayerShellEdge](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link}
  enum      [GtkLayerShellKeyboardMode](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellKeyboardMode "enum GtkLayerShellKeyboardMode"){.link}
  --------- ---------------------------------------------------------------------------------------------------------------------------------------
:::
::::

:::::: refsect1
[]{#gtk4-layer-shell-GTK4-Layer-Shell.description}

## Description

[Layer
Shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1){.ulink
target="_top"} is a Wayland protocol for desktop shell components, such
as panels, notifications and wallpapers. You can use it to anchor your
windows to a corner or edge of the output, or stretch them across the
entire output. This library aims to support all Layer Shell features,
and supports GTK popups and popovers.

This library only functions on Wayland compositors that the support
Layer Shell. \_\_It does not work on X11 or GNOME on Wayland.\_\_

::: refsect2
[]{#id-1.2.3.5.4}

### Note On Linking

If you link against libwayland you must link this library before
libwayland. See
[linking.md](https://github.com/wmww/gtk4-layer-shell/blob/main/linking.md){.ulink
target="_top"} for details.
:::

------------------------------------------------------------------------

:::: refsect2
[]{#id-1.2.3.5.5}

### Setting Window Size

If you wish to force your layer surface window to be a different size
than it is by default:

::: informalexample
+----------------------------------:+---------------------------------------------------------------+
|     1                             | ``` programlisting                                            |
|                                   | gtk_window_set_default_size(layer_gtk_window, width, height); |
|                                   | ```                                                           |
+-----------------------------------+---------------------------------------------------------------+
:::

If width or height is 0, the default is used for that axis. If the
window is anchored to opposite edges of the output(see
[`gtk_layer_set_anchor()`{.function}](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-anchor "gtk_layer_set_anchor ()"){.link}),
the size requested here is ignored. If you later wish to use the default
window size repeat the call with both width and height as 0. Setting to
1, 1 is sometimes useful to keep the window the smallest it can be while
still fitting its contents.
::::
::::::

::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::: refsect1
[]{#gtk4-layer-shell-GTK4-Layer-Shell.functions_details}

## Functions

:::: refsect2
[]{#gtk-layer-get-major-version}

### gtk_layer_get_major_version ()

``` programlisting
guint
gtk_layer_get_major_version ();
```

::: refsect3
[]{#gtk-layer-get-major-version.returns}

#### Returns

the major version number of the GTK Layer Shell library
:::
::::

------------------------------------------------------------------------

:::: refsect2
[]{#gtk-layer-get-minor-version}

### gtk_layer_get_minor_version ()

``` programlisting
guint
gtk_layer_get_minor_version ();
```

::: refsect3
[]{#gtk-layer-get-minor-version.returns}

#### Returns

the minor version number of the GTK Layer Shell library
:::
::::

------------------------------------------------------------------------

:::: refsect2
[]{#gtk-layer-get-micro-version}

### gtk_layer_get_micro_version ()

``` programlisting
guint
gtk_layer_get_micro_version ();
```

::: refsect3
[]{#gtk-layer-get-micro-version.returns}

#### Returns

the micro/patch version number of the GTK Layer Shell library
:::
::::

------------------------------------------------------------------------

:::: refsect2
[]{#gtk-layer-is-supported}

### gtk_layer_is_supported ()

``` programlisting
gboolean
gtk_layer_is_supported ();
```

May block for a Wayland roundtrip the first time it\'s called.

::: refsect3
[]{#gtk-layer-is-supported.returns}

#### Returns

`TRUE`{.literal} if the platform is Wayland and Wayland compositor
supports the zwlr_layer_shell_v1 protocol.
:::
::::

------------------------------------------------------------------------

:::: refsect2
[]{#gtk-layer-get-protocol-version}

### gtk_layer_get_protocol_version ()

``` programlisting
guint
gtk_layer_get_protocol_version ();
```

May block for a Wayland roundtrip the first time it\'s called.

::: refsect3
[]{#gtk-layer-get-protocol-version.returns}

#### Returns

version of the zwlr_layer_shell_v1 protocol supported by the compositor
or 0 if the protocol is not supported.
:::
::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-init-for-window}

### gtk_layer_init_for_window ()

``` programlisting
void
gtk_layer_init_for_window (GtkWindow *window);
```

Set the *`window`* up to be a layer surface once it is mapped. this must
be called before the *`window`* is realized.

:::: refsect3
[]{#gtk-layer-init-for-window.parameters}

#### Parameters

::: informaltable
  -------- --------------------------------------------------------- ---
  window   A [GtkWindow]{.type} to be turned into a layer surface.    
  -------- --------------------------------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-is-layer-window}

### gtk_layer_is_layer_window ()

``` programlisting
gboolean
gtk_layer_is_layer_window (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-is-layer-window.parameters}

#### Parameters

::: informaltable
  -------- ---------------------------------------------------------------- ---
  window   A [GtkWindow]{.type} that may or may not have a layer surface.    
  -------- ---------------------------------------------------------------- ---
:::
::::

::: refsect3
[]{#gtk-layer-is-layer-window.returns}

#### Returns

if *`window`* has been initialized as a layer surface.
:::
::::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-zwlr-layer-surface-v1}

### gtk_layer_get_zwlr_layer_surface_v1 ()

``` programlisting
struct zwlr_layer_surface_v1 *
gtk_layer_get_zwlr_layer_surface_v1 (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-get-zwlr-layer-surface-v1.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-zwlr-layer-surface-v1.returns}

#### Returns

The underlying layer surface Wayland object.

[\[[[nullable]{.acronym}](http://foldoc.org/nullable)\]]{.annotation}
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-namespace}

### gtk_layer_set_namespace ()

``` programlisting
void
gtk_layer_set_namespace (GtkWindow *window,
                         char const*name_space);
```

Set the \"namespace\" of the surface.

No one is quite sure what this is for, but it probably should be
something generic (\"panel\", \"osk\", etc). The *`name_space`* string
is copied, and caller maintains ownership of original. If the window is
currently mapped, it will get remapped so the change can take effect.

Default is \"gtk4-layer-shell\" (which will be used if set to
`NULL`{.literal})

:::: refsect3
[]{#gtk-layer-set-namespace.parameters}

#### Parameters

::: informaltable
  ------------ -------------------------------------- -----------------------------------------------------------------------------------------------------------------------------------------
  window       A layer surface.                        
  name_space   The namespace of this layer surface.   [\[[[transfer none]{.acronym}](http://foldoc.org/transfer%20none)\]\[[[nullable]{.acronym}](http://foldoc.org/nullable)\]]{.annotation}
  ------------ -------------------------------------- -----------------------------------------------------------------------------------------------------------------------------------------
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-namespace}

### gtk_layer_get_namespace ()

``` programlisting
const char *
gtk_layer_get_namespace (GtkWindow *window);
```

NOTE: this function does not return ownership of the string. Do not free
the returned string. Future calls into the library may invalidate the
returned string.

:::: refsect3
[]{#gtk-layer-get-namespace.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-namespace.returns}

#### Returns

a reference to the namespace property. If namespace is unset, returns
the default namespace(\"gtk4-layer-shell\"). Never returns
`NULL`{.literal}.

[\[[[transfer
none]{.acronym}](http://foldoc.org/transfer%20none)\]\[[[not
nullable]{.acronym}](http://foldoc.org/not%20nullable)\]]{.annotation}
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-layer}

### gtk_layer_set_layer ()

``` programlisting
void
gtk_layer_set_layer (GtkWindow *window,
                     GtkLayerShellLayer layer);
```

Set the \"layer\" on which the surface appears(controls if it is over
top of or below other surfaces). The layer may be changed on-the-fly in
the current version of the layer shell protocol, but on compositors that
only support an older version the *`window`* is remapped so the change
can take effect.

Default is
[`GTK_LAYER_SHELL_LAYER_TOP`{.literal}](gtk4-layer-shell-GTK4-Layer-Shell.html#GTK-LAYER-SHELL-LAYER-TOP:CAPS){.link}

:::: refsect3
[]{#gtk-layer-set-layer.parameters}

#### Parameters

::: informaltable
  -------- ------------------------------------------ ---
  window   A layer surface.                            
  layer    The layer on which this surface appears.    
  -------- ------------------------------------------ ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-layer}

### gtk_layer_get_layer ()

``` programlisting
GtkLayerShellLayer
gtk_layer_get_layer (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-get-layer.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-layer.returns}

#### Returns

the current layer.
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-monitor}

### gtk_layer_set_monitor ()

``` programlisting
void
gtk_layer_set_monitor (GtkWindow *window,
                       GdkMonitor *monitor);
```

Set the output for the window to be placed on, or `NULL`{.literal} to
let the compositor choose. If the window is currently mapped, it will
get remapped so the change can take effect.

Default is `NULL`{.literal}

:::: refsect3
[]{#gtk-layer-set-monitor.parameters}

#### Parameters

::: informaltable
  --------- -------------------------------------------------------------------------------------------------- -----------------------------------------------------------------------
  window    A layer surface.                                                                                    
  monitor   The output this layer surface will be placed on (`NULL`{.literal} to let the compositor decide).   [\[[[nullable]{.acronym}](http://foldoc.org/nullable)\]]{.annotation}
  --------- -------------------------------------------------------------------------------------------------- -----------------------------------------------------------------------
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-monitor}

### gtk_layer_get_monitor ()

``` programlisting
GdkMonitor *
gtk_layer_get_monitor (GtkWindow *window);
```

NOTE: To get which monitor the surface is actually on, use
`gdk_display_get_monitor_at_surface()`{.function}.

:::: refsect3
[]{#gtk-layer-get-monitor.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-monitor.returns}

#### Returns

the monitor this surface will/has requested to be on.

[\[[[transfer
none]{.acronym}](http://foldoc.org/transfer%20none)\]\[[[nullable]{.acronym}](http://foldoc.org/nullable)\]]{.annotation}
:::
::::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-set-anchor}

### gtk_layer_set_anchor ()

``` programlisting
void
gtk_layer_set_anchor (GtkWindow *window,
                      GtkLayerShellEdge edge,
                      gboolean anchor_to_edge);
```

Set whether *`window`* should be anchored to *`edge`* .

::: itemizedlist
- If two perpendicular edges are anchored, the surface with be anchored
  to that corner

- If two opposite edges are anchored, the window will be stretched
  across the screen in that direction
:::

Default is `FALSE`{.literal} for each
[[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link}

:::: refsect3
[]{#gtk-layer-set-anchor.parameters}

#### Parameters

::: informaltable
  ---------------- ----------------------------------------------------------------------------------------------------------------------------------------------------------------- ---
  window           A layer surface.                                                                                                                                                   
  edge             A [[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link} this layer surface may be anchored to.    
  anchor_to_edge   Whether or not to anchor this layer surface to *`edge`* .                                                                                                          
  ---------------- ----------------------------------------------------------------------------------------------------------------------------------------------------------------- ---
:::
::::
::::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-anchor}

### gtk_layer_get_anchor ()

``` programlisting
gboolean
gtk_layer_get_anchor (GtkWindow *window,
                      GtkLayerShellEdge edge);
```

:::: refsect3
[]{#gtk-layer-get-anchor.parameters}

#### Parameters

::: informaltable
  -------- ---------------------------------------------------------- ---
  window   A layer surface.                                            
  edge     the edge to which the surface may or may not be anchored    
  -------- ---------------------------------------------------------- ---
:::
::::

::: refsect3
[]{#gtk-layer-get-anchor.returns}

#### Returns

if this surface is anchored to the given edge.
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-margin}

### gtk_layer_set_margin ()

``` programlisting
void
gtk_layer_set_margin (GtkWindow *window,
                      GtkLayerShellEdge edge,
                      int margin_size);
```

Set the margin for a specific *`edge`* of a *`window`* . Effects both
surface\'s distance from the edge and its exclusive zone size(if auto
exclusive zone enabled).

Default is 0 for each
[[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link}

:::: refsect3
[]{#gtk-layer-set-margin.parameters}

#### Parameters

::: informaltable
  ------------- --------------------------------------------------------------------------------------------------------------------------------------------------------- ---
  window        A layer surface.                                                                                                                                           
  edge          The [[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link} for which to set the margin.    
  margin_size   The margin for *`edge`* to be set.                                                                                                                         
  ------------- --------------------------------------------------------------------------------------------------------------------------------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-margin}

### gtk_layer_get_margin ()

``` programlisting
int
gtk_layer_get_margin (GtkWindow *window,
                      GtkLayerShellEdge edge);
```

:::: refsect3
[]{#gtk-layer-get-margin.parameters}

#### Parameters

::: informaltable
  -------- ------------------------ ---
  window   A layer surface.          
  edge     the margin edge to get    
  -------- ------------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-margin.returns}

#### Returns

the size of the margin for the given edge.
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-exclusive-zone}

### gtk_layer_set_exclusive_zone ()

``` programlisting
void
gtk_layer_set_exclusive_zone (GtkWindow *window,
                              int exclusive_zone);
```

Has no effect unless the surface is anchored to an edge. Requests that
the compositor does not place other surfaces within the given exclusive
zone of the anchored edge. For example, a panel can request to not be
covered by maximized windows. See wlr-layer-shell-unstable-v1.xml for
details.

Default is 0

:::: refsect3
[]{#gtk-layer-set-exclusive-zone.parameters}

#### Parameters

::: informaltable
  ---------------- --------------------------------- ---
  window           A layer surface.                   
  exclusive_zone   The size of the exclusive zone.    
  ---------------- --------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-exclusive-zone}

### gtk_layer_get_exclusive_zone ()

``` programlisting
int
gtk_layer_get_exclusive_zone (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-get-exclusive-zone.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-exclusive-zone.returns}

#### Returns

the window\'s exclusive zone (which may have been set manually or
automatically)
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-auto-exclusive-zone-enable}

### gtk_layer_auto_exclusive_zone_enable ()

``` programlisting
void
gtk_layer_auto_exclusive_zone_enable (GtkWindow *window);
```

When auto exclusive zone is enabled, exclusive zone is automatically set
to the size of the *`window`* + relevant margin. To disable auto
exclusive zone, just set the exclusive zone to 0 or any other fixed
value.

NOTE: you can control the auto exclusive zone by changing the margin on
the non-anchored edge. This behavior is specific to gtk4-layer-shell and
not part of the underlying protocol

:::: refsect3
[]{#gtk-layer-auto-exclusive-zone-enable.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-auto-exclusive-zone-is-enabled}

### gtk_layer_auto_exclusive_zone_is_enabled ()

``` programlisting
gboolean
gtk_layer_auto_exclusive_zone_is_enabled
                               (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-auto-exclusive-zone-is-enabled.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-auto-exclusive-zone-is-enabled.returns}

#### Returns

if the surface\'s exclusive zone is set to change based on the window\'s
size
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-exclusive-edge-enabled}

### gtk_layer_set_exclusive_edge_enabled ()

``` programlisting
void
gtk_layer_set_exclusive_edge_enabled (GtkWindow *window,
                                      GtkLayerShellEdge edge,
                                      gboolean enable);
```

Used to settle ambiguities when anchored to multiple edges. The Wayland
protocol only allows being exclusive on a single edge at a time, and it
must be an edge the surface is anchored to. If anchored to one or three
edges, the main edge is selected automatically if enabled. Only has an
effect on Wayland compositors supporting protocol version \>=5
(https://wayland.app/protocols/wlr-layer-shell-unstable-v1[compositor-support]{.type})

Default is `TRUE`{.literal} for each
[[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link}

:::: refsect3
[]{#gtk-layer-set-exclusive-edge-enabled.parameters}

#### Parameters

::: informaltable
  -------- ----------------------------------------------------------------------------------------------------------------------------------------------------------------- ---
  window   A layer surface.                                                                                                                                                   
  edge     A [[GtkLayerShellEdge]{.type}](gtk4-layer-shell-GTK4-Layer-Shell.html#GtkLayerShellEdge "enum GtkLayerShellEdge"){.link} this layer surface may be anchored to.    
  enable   Whether or not to to have an exclusive zone on *`edge`* .                                                                                                          
  -------- ----------------------------------------------------------------------------------------------------------------------------------------------------------------- ---
:::
::::

Since: 1.4
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-exclusive-edge-enabled}

### gtk_layer_get_exclusive_edge_enabled ()

``` programlisting
gboolean
gtk_layer_get_exclusive_edge_enabled (GtkWindow *window,
                                      GtkLayerShellEdge edge);
```

:::: refsect3
[]{#gtk-layer-get-exclusive-edge-enabled.parameters}

#### Parameters

::: informaltable
  -------- ------------------------------------------------------------ ---
  window   A layer surface.                                              
  edge     the edge to which the surface may or may not be anchorable    
  -------- ------------------------------------------------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-exclusive-edge-enabled.returns}

#### Returns

if exclusive zone is enabled for the given edge, may or may not actually
have an exclusive zone, depending on anchors.
:::

Since: 1.4
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-keyboard-mode}

### gtk_layer_set_keyboard_mode ()

``` programlisting
void
gtk_layer_set_keyboard_mode (GtkWindow *window,
                             GtkLayerShellKeyboardMode mode);
```

Sets if/when *`window`* should receive keyboard events from the
compositor, see GtkLayerShellKeyboardMode for details. To control
mouse/touch interactivity use input regions, see
[[61]{.type}](https://github.com/wmww/gtk4-layer-shell/issues/61){.ulink
target="_top"} for details.

Default is
[`GTK_LAYER_SHELL_KEYBOARD_MODE_NONE`{.literal}](gtk4-layer-shell-GTK4-Layer-Shell.html#GTK-LAYER-SHELL-KEYBOARD-MODE-NONE:CAPS){.link}

:::: refsect3
[]{#gtk-layer-set-keyboard-mode.parameters}

#### Parameters

::: informaltable
  -------- ----------------------------------------------- ---
  window   A layer surface.                                 
  mode     The type of keyboard interactivity requested.    
  -------- ----------------------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-keyboard-mode}

### gtk_layer_get_keyboard_mode ()

``` programlisting
GtkLayerShellKeyboardMode
gtk_layer_get_keyboard_mode (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-get-keyboard-mode.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-keyboard-mode.returns}

#### Returns

current keyboard interactivity mode for *`window`* .
:::
::::::

------------------------------------------------------------------------

::::: refsect2
[]{#gtk-layer-set-respect-close}

### gtk_layer_set_respect_close ()

``` programlisting
void
gtk_layer_set_respect_close (GtkWindow *window,
                             gboolean respect_close);
```

Compositors may send the `zwlr_layer_surface_v1.closed`{.literal} event
in some cases (such as when an output is destroyed). Prior to v1.3 this
always triggered a GTK `close-request`{.literal} signal, which would
destroy the window if not intercepted by application code. In v1.3+ this
behavior is disabled by default, and can be turned back on by calling
this function with `TRUE`{.literal}. To handle the `.closed`{.literal}
event without destroying your window turn respect_close on and connect a
`close-request`{.literal} listener that returns `TRUE`{.literal}.

:::: refsect3
[]{#gtk-layer-set-respect-close.parameters}

#### Parameters

::: informaltable
  --------------- ----------------------------------------- ---
  window          A layer surface.                           
  respect_close   If to forward the .closed event to GTK.    
  --------------- ----------------------------------------- ---
:::
::::

Since: 1.3
:::::

------------------------------------------------------------------------

:::::: refsect2
[]{#gtk-layer-get-respect-close}

### gtk_layer_get_respect_close ()

``` programlisting
gboolean
gtk_layer_get_respect_close (GtkWindow *window);
```

:::: refsect3
[]{#gtk-layer-get-respect-close.parameters}

#### Parameters

::: informaltable
  -------- ------------------ ---
  window   A layer surface.    
  -------- ------------------ ---
:::
::::

::: refsect3
[]{#gtk-layer-get-respect-close.returns}

#### Returns

if the respect_close behavior is enabled, see
[`gtk_layer_set_respect_close()`{.function}](gtk4-layer-shell-GTK4-Layer-Shell.html#gtk-layer-set-respect-close "gtk_layer_set_respect_close ()"){.link}
:::

Since: 1.3
::::::
:::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::

::::::::::::: refsect1
[]{#gtk4-layer-shell-GTK4-Layer-Shell.other_details}

## Types and Values

::: refsect2
[]{#GTK4-LAYER-SHELL-EXPORT:CAPS}

### GTK4_LAYER_SHELL_EXPORT

``` programlisting
#define             GTK4_LAYER_SHELL_EXPORT
```
:::

------------------------------------------------------------------------

::::: refsect2
[]{#GtkLayerShellLayer}

### enum GtkLayerShellLayer

:::: refsect3
[]{#GtkLayerShellLayer.members}

#### Members

::: informaltable
  -------------------------------------------------------------------------------- ------------------------------------------------------------------------------------------------------------------------- ---
  []{#GTK-LAYER-SHELL-LAYER-BACKGROUND:CAPS}GTK_LAYER_SHELL_LAYER_BACKGROUND       The background layer.                                                                                                      
  []{#GTK-LAYER-SHELL-LAYER-BOTTOM:CAPS}GTK_LAYER_SHELL_LAYER_BOTTOM               The bottom layer.                                                                                                          
  []{#GTK-LAYER-SHELL-LAYER-TOP:CAPS}GTK_LAYER_SHELL_LAYER_TOP                     The top layer.                                                                                                             
  []{#GTK-LAYER-SHELL-LAYER-OVERLAY:CAPS}GTK_LAYER_SHELL_LAYER_OVERLAY             The overlay layer.                                                                                                         
  []{#GTK-LAYER-SHELL-LAYER-ENTRY-NUMBER:CAPS}GTK_LAYER_SHELL_LAYER_ENTRY_NUMBER   Should not be used except to get the number of entries. (NOTE: may change in future releases as more entries are added)    
  -------------------------------------------------------------------------------- ------------------------------------------------------------------------------------------------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

::::: refsect2
[]{#GtkLayerShellEdge}

### enum GtkLayerShellEdge

:::: refsect3
[]{#GtkLayerShellEdge.members}

#### Members

::: informaltable
  ------------------------------------------------------------------------------ ------------------------------------------------------------------------------------------------------------------------- ---
  []{#GTK-LAYER-SHELL-EDGE-LEFT:CAPS}GTK_LAYER_SHELL_EDGE_LEFT                   The left edge of the screen.                                                                                               
  []{#GTK-LAYER-SHELL-EDGE-RIGHT:CAPS}GTK_LAYER_SHELL_EDGE_RIGHT                 The right edge of the screen.                                                                                              
  []{#GTK-LAYER-SHELL-EDGE-TOP:CAPS}GTK_LAYER_SHELL_EDGE_TOP                     The top edge of the screen.                                                                                                
  []{#GTK-LAYER-SHELL-EDGE-BOTTOM:CAPS}GTK_LAYER_SHELL_EDGE_BOTTOM               The bottom edge of the screen.                                                                                             
  []{#GTK-LAYER-SHELL-EDGE-ENTRY-NUMBER:CAPS}GTK_LAYER_SHELL_EDGE_ENTRY_NUMBER   Should not be used except to get the number of entries. (NOTE: may change in future releases as more entries are added)    
  ------------------------------------------------------------------------------ ------------------------------------------------------------------------------------------------------------------------- ---
:::
::::
:::::

------------------------------------------------------------------------

::::: refsect2
[]{#GtkLayerShellKeyboardMode}

### enum GtkLayerShellKeyboardMode

:::: refsect3
[]{#GtkLayerShellKeyboardMode.members}

#### Members

::: informaltable
  ------------------------------------------------------------------------------------------------ -------------------------------------------------------------------------------------------------------------------------------------- ---
  []{#GTK-LAYER-SHELL-KEYBOARD-MODE-NONE:CAPS}GTK_LAYER_SHELL_KEYBOARD_MODE_NONE                   This window should not receive keyboard events.                                                                                         
  []{#GTK-LAYER-SHELL-KEYBOARD-MODE-EXCLUSIVE:CAPS}GTK_LAYER_SHELL_KEYBOARD_MODE_EXCLUSIVE         This window should have exclusive focus if it is on the top or overlay layer.                                                           
  []{#GTK-LAYER-SHELL-KEYBOARD-MODE-ON-DEMAND:CAPS}GTK_LAYER_SHELL_KEYBOARD_MODE_ON_DEMAND         The user should be able to focus and unfocues this window in an implementation defined way. Not supported for protocol version \< 4.    
  []{#GTK-LAYER-SHELL-KEYBOARD-MODE-ENTRY-NUMBER:CAPS}GTK_LAYER_SHELL_KEYBOARD_MODE_ENTRY_NUMBER   Should not be used except to get the number of entries. (NOTE: may change in future releases as more entries are added)                 
  ------------------------------------------------------------------------------------------------ -------------------------------------------------------------------------------------------------------------------------------------- ---
:::
::::
:::::
:::::::::::::
:::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::::

::: footer

------------------------------------------------------------------------

Generated by GTK-Doc V1.34.0
:::
