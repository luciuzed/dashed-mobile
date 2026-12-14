use dashed_model::{MAX_IMAGES, Widget, WidgetImage, WidgetRect};

const TWO_COLUMNS: f64 = 680.0;
const THREE_COLUMNS: f64 = 900.0;
const GAP: f64 = 16.0;
const MAX_POSITION: f64 = 12_000.0;
const MAX_SIZE: f64 = 4_000.0;

struct WidgetSize {
    min_width: f64,
    min_height: f64,
    default_height: f64,
}

fn dimensions(widget: Widget) -> WidgetSize {
    let (min_width, min_height, default_height) = match widget {
        Widget::Clock => (190.0, 155.0, 166.0),
        Widget::Media => (208.0, 160.0, 180.0),
        Widget::Tasks => (260.0, 200.0, 304.0),
        Widget::Note => (280.0, 215.0, 340.0),
        Widget::Calendar => (240.0, 240.0, 330.0),
        Widget::Focus => (220.0, 200.0, 200.0),
        Widget::Stats => (208.0, 200.0, 208.0),
        Widget::Image(_) => (84.0, 72.0, 224.0),
    };
    WidgetSize {
        min_width,
        min_height,
        default_height,
    }
}

fn available(widget: Widget, media: bool, stats: bool) -> bool {
    (widget != Widget::Media || media) && (widget != Widget::Stats || stats)
}

fn defaults(width: f64, media: bool, stats: bool) -> Vec<WidgetRect> {
    let mut layout = Vec::new();
    let mut append = |widget, x, y, width, height| {
        layout.push(WidgetRect {
            widget,
            x,
            y,
            width,
            height,
            z: layout.len() + 1,
            image: None,
        });
    };
    if width < TWO_COLUMNS {
        let mut y = 0.0;
        for widget in Widget::DEFAULT
            .into_iter()
            .filter(|&widget| available(widget, media, stats))
        {
            let height = dimensions(widget).default_height;
            append(widget, 0.0, y, width, height);
            y += height + GAP;
        }
        return layout;
    }

    let rail = (width * 0.235).round().clamp(240.0, 284.0);
    let three_columns = width >= THREE_COLUMNS;
    let right_column = if three_columns { rail + GAP } else { 0.0 };
    let center = width - rail - GAP - right_column;
    let mut y = 0.0;
    for widget in [Widget::Clock, Widget::Media, Widget::Stats]
        .into_iter()
        .filter(|&widget| available(widget, media, stats))
    {
        let height = dimensions(widget).default_height;
        append(widget, 0.0, y, rail, height);
        y += height + GAP;
    }
    append(Widget::Tasks, rail + GAP, 0.0, center, 310.0);
    append(Widget::Note, rail + GAP, 326.0, center, 376.0);
    if three_columns {
        let right = rail + GAP + center + GAP;
        append(Widget::Calendar, right, 0.0, rail, 486.0);
        append(Widget::Focus, right, 502.0, rail, 200.0);
    } else {
        append(Widget::Calendar, 0.0, y, rail, 380.0);
        append(Widget::Focus, rail + GAP, 718.0, center, 200.0);
    }
    layout
}

fn next_top(layout: &[WidgetRect]) -> f64 {
    layout
        .iter()
        .map(|rect| rect.y + rect.height + GAP)
        .fold(0.0, f64::max)
        .min(MAX_POSITION)
}

pub(super) fn positioned(
    saved: &[WidgetRect],
    width: f64,
    media: bool,
    stats: bool,
) -> Vec<WidgetRect> {
    let mut rects = saved.to_vec();
    // Reset keeps photo copies but removes the other saved positions.
    if rects
        .iter()
        .all(|rect| matches!(rect.widget, Widget::Image(_)))
    {
        rects.sort_by_key(|rect| rect.z);
        let mut base = defaults(width, media, stats);
        for mut rect in rects {
            rect.z = base.len() + 1;
            base.push(rect);
        }
        rects = base;
    } else {
        for widget in Widget::DEFAULT
            .into_iter()
            .filter(|&widget| available(widget, media, stats))
        {
            if rects.iter().any(|rect| rect.widget == widget) {
                continue;
            }
            let height = dimensions(widget).default_height;
            let z = (1..=Widget::DEFAULT.len() + MAX_IMAGES)
                .find(|z| rects.iter().all(|rect| rect.z != *z))
                .expect("a missing widget has an available layer");
            rects.push(WidgetRect {
                widget,
                x: 0.0,
                y: next_top(&rects),
                width: width.min(440.0),
                height,
                z,
                image: None,
            });
        }
    }

    let needs_reflow = rects
        .iter()
        .any(|rect| rect.x > 0.0 && rect.x + rect.width > width + 1.0);
    if needs_reflow {
        rects.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        let mut y: f64 = 0.0;
        for rect in rects
            .iter_mut()
            .filter(|rect| available(rect.widget, media, stats))
        {
            rect.x = 0.0;
            rect.y = y.min(MAX_POSITION);
            y += rect.height + GAP;
        }
    }
    for rect in &mut rects {
        rect.width = rect.width.min(width).round();
        rect.x = rect.x.min(width - rect.width).max(0.0);
    }
    rects
}

pub(super) fn place_image(
    layout: &mut Vec<WidgetRect>,
    width: f64,
    image: WidgetImage,
    natural_width: f64,
    natural_height: f64,
) -> bool {
    let Some(widget) = (0..MAX_IMAGES as u8)
        .map(Widget::Image)
        .find(|id| layout.iter().all(|rect| rect.widget != *id))
    else {
        return false;
    };
    let scale = (width.min(360.0) / natural_width).min(280.0 / natural_height);
    let WidgetSize {
        min_width,
        min_height,
        ..
    } = dimensions(widget);
    let z = layout.len() + 1;
    layout.sort_by_key(|rect| rect.z);
    for (index, rect) in layout.iter_mut().enumerate() {
        rect.z = index + 1;
    }
    layout.push(WidgetRect {
        widget,
        x: 0.0,
        y: next_top(layout),
        width: (natural_width * scale).round().max(min_width),
        height: (natural_height * scale).round().max(min_height),
        z,
        image: Some(image),
    });
    true
}

pub(super) fn move_rect(
    rect: &WidgetRect,
    edge: &str,
    dx: f64,
    dy: f64,
    board_width: f64,
) -> WidgetRect {
    let mut next = rect.clone();
    if edge == "move" {
        next.x = (rect.x + dx).clamp(0.0, (board_width - rect.width).max(0.0));
        next.y = (rect.y + dy).clamp(0.0, MAX_POSITION);
        return next;
    }
    let WidgetSize {
        min_width,
        min_height,
        ..
    } = dimensions(rect.widget);
    let right = rect.x + rect.width;
    let bottom = rect.y + rect.height;
    if edge.contains('w') {
        next.x = (rect.x + dx).clamp((right - MAX_SIZE).max(0.0), (right - min_width).max(0.0));
        next.width = right - next.x;
    }
    if edge.contains('n') {
        next.y = (rect.y + dy).clamp(
            (bottom - MAX_SIZE).max(0.0),
            (bottom - min_height).clamp(0.0, MAX_POSITION),
        );
        next.height = bottom - next.y;
    }
    if edge.contains('e') {
        let max = (board_width - rect.x).clamp(1.0, MAX_SIZE);
        next.width = (rect.width + dx).clamp(min_width.min(max), max);
    }
    if edge.contains('s') {
        next.height = (rect.height + dy).clamp(min_height, MAX_SIZE);
    }
    if let Some(image) = &mut next.image
        && (next.width != rect.width || next.height != rect.height)
    {
        image.cropped = true;
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calendar_moves_to_the_right_column_at_900_pixels() {
        let calendar_x = |width| {
            defaults(width, false, false)
                .into_iter()
                .find(|rect| rect.widget == Widget::Calendar)
                .unwrap()
                .x
        };

        assert_eq!(calendar_x(899.0), 0.0);
        assert_eq!(calendar_x(900.0), 660.0);
    }

    #[test]
    fn a_phone_stacks_only_the_widgets_available_on_that_device() {
        let layout = positioned(&[], 350.0, false, true);
        let widgets: Vec<_> = layout.iter().map(|rect| rect.widget).collect();

        assert_eq!(widgets.len(), 6);
        assert!(widgets.contains(&Widget::Stats));
        assert!(!widgets.contains(&Widget::Media));
        assert_eq!(layout[1].y, layout[0].height + GAP);
    }

    #[test]
    fn a_wide_saved_layout_reflows_when_the_phone_turns_upright() {
        let wide = positioned(&[], 1000.0, true, true);
        let narrow = positioned(&wide, 320.0, true, true);

        for rect in &narrow {
            assert_eq!(rect.x, 0.0);
            assert!(rect.width <= 320.0);
        }
        for pair in narrow.windows(2) {
            assert!(pair[0].y + pair[0].height <= pair[1].y);
        }
    }

    #[test]
    fn moving_the_clock_stops_at_the_board_edges() {
        let clock = &defaults(380.0, false, false)[0];
        let moved = move_rect(clock, "move", 1000.0, -25.0, 400.0);

        assert_eq!(moved.x, 20.0);
        assert_eq!(moved.y, 0.0);
    }

    #[test]
    fn resizing_from_the_corner_preserves_the_opposite_corner() {
        let clock = &defaults(380.0, false, false)[0];
        let smaller = move_rect(clock, "nw", 20.0, 5.0, 380.0);

        assert_eq!(smaller.x + smaller.width, clock.width);
        assert_eq!(smaller.y + smaller.height, clock.height);
        assert_eq!(smaller.height, 161.0);
    }

    fn photo() -> WidgetImage {
        WidgetImage {
            name: "Map.png".into(),
            source: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=".into(),
            cropped: false,
        }
    }

    #[test]
    fn resizing_a_photo_crops_it_but_moving_it_does_not() {
        let mut layout = Vec::new();
        assert!(place_image(&mut layout, 320.0, photo(), 1600.0, 800.0));
        let first = &layout[0];
        assert_eq!((first.width, first.height), (320.0, 160.0));

        let moved = move_rect(first, "move", 0.0, 10.0, 320.0);
        let resized = move_rect(&moved, "s", 0.0, 20.0, 320.0);

        assert!(!moved.image.unwrap().cropped);
        assert!(resized.image.unwrap().cropped);
    }

    #[test]
    fn a_removed_photo_frees_its_slot() {
        let mut layout = Vec::new();
        for _ in 0..MAX_IMAGES {
            assert!(place_image(&mut layout, 320.0, photo(), 500.0, 400.0));
        }
        assert!(!place_image(&mut layout, 320.0, photo(), 500.0, 400.0));

        let removed = layout.remove(3);
        assert!(place_image(&mut layout, 320.0, photo(), 500.0, 400.0));

        let replacement = layout.last().unwrap();
        assert_eq!(replacement.widget, removed.widget);
        assert_eq!(replacement.z, MAX_IMAGES);
    }
}
