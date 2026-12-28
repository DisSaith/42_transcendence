use gloo_net::http::Request;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::{html, prelude::*};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData, PointerEvent};
use std::time::Duration;
use rand::seq::IndexedRandom;

//What is sent to the backend
#[derive(Serialize)]
struct DrawingPayload {
    pixels: Vec<u8>,
}


//The list of labels : the words to draw
const WORDS: &str = include_str!("../list.txt");

//Generate a random word from the list WORDS
fn random_word() -> &'static str {
    let words: Vec<&str> = WORDS
        .lines()
        .map(str::trim)
        .filter(|w| !w.is_empty()) // skip blank lines
        .collect();

    let mut rng = rand::rng(); // rand::rngs::ThreadRng
    words.choose(&mut rng).copied().unwrap_or("?") // None if the list is empty
}


//Pixels fainter than this are ignored when cropping (0..255)
//Useful because we need the real strokes, not the eraser leftovers 
const INK_THRESHOLD: u8 = 32;

// Converts the RGBA pixels of the canvas into a centered 28x28 grayscale image.
// Returns None if nothing is drawn.
fn to_28x28(rgba: &[u8], width: usize) -> Option<Vec<u8>> {

    //The background is transparent, so we don't need the rgb, only the alpha
    let alpha = |i: usize| rgba[i * 4 + 3];

    let (mut min_x, mut min_y, mut max_x, mut max_y) = (usize::MAX, usize::MAX, 0, 0);
    for i in 0..rgba.len() / 4 {
        if alpha(i) > INK_THRESHOLD {
            let (x, y) = (i % width, i / width);
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x == usize::MAX {
        return None;
    }

    //box with a 2 cell margin
    let box_w = (max_x - min_x + 1) as f64;
    let box_h = (max_y - min_y + 1) as f64;
    let side = box_w.max(box_h) * 28 as f64 / (28 - 4) as f64;
    let left = min_x as f64 + box_w / 2.0 - side / 2.0;
    let top = min_y as f64 + box_h / 2.0 - side / 2.0;


    let mut sums: Vec<u32> = vec![0; 28*28];

    //Visit every pixel of the drawing, find its cell and add its opacity to that cell's total.
    let cell = |pos: usize, start: f64| {
        (((pos as f64 + 0.5 - start) * 28 as f64 / side) as usize).min(28 - 1)
    };
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            sums[cell(y, top) * 28 + cell(x, left)] += alpha(y * width + x) as u32;
        }
    }

    //Normalize in [0, 255]
    let max = *sums.iter().max()?;
    Some(sums.iter().map(|&v| (v as u64 * 255 / max as u64) as u8).collect())
}



#[component]
pub fn GamePage() -> impl IntoView {
    view! {
        <div class="qd-card-wide">
            <h1 class="qd-title">"Game"</h1>
            <Timer seconds=60 />
            <DrawingCanvas />
        </div>
    }
}

#[component]
pub fn DrawingCanvas() -> impl IntoView {
    //Creation of the Canvas
    //using html's Canvas and storing it in a Leptos NodeRef
    let canvas_ref = NodeRef::<html::Canvas>::new();

    //Leptos::prelude : signal(value) returns a (ReadSignal<T>, WriteSignal<T>) pair (here booleans).
    // .get() and .get_untracked() to read drawing
    // .set(value) to write set_drawing
    let (drawing, set_drawing) = signal(false);

    let (erasing, set_erasing) = signal(false);

    //CanvasRenderingContext2d : Part of the Canvas API
    //Used as an interface for drawing
    //It is the instance of the Canvas
    let ctx = move || -> Option<CanvasRenderingContext2d> {
        //get the Canvas element
        let canvas: HtmlCanvasElement = canvas_ref.get()?;

        //ask the browser for a 2D context.
        //Type: Result<Option<js_sys::Object>, JsValue>
        match canvas.get_context("2d") {
            //get 'obj' and do a dynamic cast to CRC2D. Then check if the cast worked.
            Ok(Some(obj)) => obj.dyn_into::<CanvasRenderingContext2d>().ok(),
            Ok(None) => None, // browser returned no context
            Err(_) => None,   // the JS call threw an error
        }
    };

    //PointerEvent comes from the html Canvas component
    let on_down = move |ev: PointerEvent| {
        set_drawing.set(true);
        if let Some(ctx) = ctx() {
            let (op, width) = if erasing.get_untracked() {
                ("destination-out", 20.0) // removes pixels
            } else {
                ("source-over", 3.0) // normal drawing
            };
            let _ = ctx.set_global_composite_operation(op);
            ctx.set_line_width(width);
            ctx.set_line_cap("round");
            ctx.begin_path();
            ctx.move_to(ev.offset_x() as f64, ev.offset_y() as f64);
        }
    };

    let on_move = move |ev: PointerEvent| {
        if !drawing.get_untracked() {
            return;
        }
        if let Some(ctx) = ctx() {
            ctx.line_to(ev.offset_x() as f64, ev.offset_y() as f64);
            ctx.stroke();
        }
    };

    let stop = move |_| {
        set_drawing.set(false);
        set_erasing.set(false);
    };

    let toggle_eraser = move |_| set_erasing.update(|e| *e = !*e);

    //Clear a rectangle from (0, 0) to (max_x, max_y), so the entire canvas
    let clear = move |_| {
        if let (Some(canvas), Some(ctx)) = (canvas_ref.get(), ctx()) {
            ctx.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
        }
    };

    let export = move |_| {
        let (Some(canvas), Some(ctx)) = (canvas_ref.get(), ctx()) else {
            return;
        };
        let (w, h) = (canvas.width(), canvas.height());
        let Ok(image) = ctx.get_image_data(0.0, 0.0, w as f64, h as f64) else {
            return;
        };
        let Some(pixels) = to_28x28(&image.data(), w as usize) else {
            return; // empty canvas
        };

        for row in pixels.chunks(28) {
            let line: String = row.iter().map(|v| format!("{v:4}")).collect();
            leptos::logging::log!("{}", line);
        }
    };

    view! {
        <div>
            <canvas
                node_ref=canvas_ref
                width="800"
                height="500"
                style="border:1px solid #ccc; touch-action:none"
                on:pointerdown=on_down
                on:pointermove=on_move
                on:pointerup=stop
                on:pointerleave=stop
            />
            <div class="qd-actions">
                <button type="button" class="qd-btn qd-btn-secondary" on:click=clear>
                    "Effacer"
                </button>
                <button type="button" class="qd-btn qd-btn-secondary" on:click=toggle_eraser>
                    {move || if erasing.get() { "Crayon" } else { "Gomme" }}
                </button>
                <button type="button" class="qd-btn" on:click=export>
                    "Envoyer le dessin"
                </button>
            </div>
        </div>
    }
}

#[component]
pub fn Timer(seconds: u32) -> impl IntoView {
    let (remaining, set_remaining) = signal(seconds);

    // Runs the closure once per second
    let handle = set_interval_with_handle(
        move || set_remaining.update(|s| *s = s.saturating_sub(1)),
        Duration::from_secs(1),
    )
    .expect("could not start the timer");

    // Stop the interval when time is up
    Effect::new(move |_| {
        if remaining.get() == 0 {
            handle.clear();
        }
    });

    // Stop it too if the player leaves the page
    on_cleanup(move || handle.clear());

    view! {
        <p class="qd-subtitle">"Temps restant : " {remaining} " s"</p>
    }
}

#[component]
pub fn CurrentWord() -> impl IntoView {
    let (word, set_word) = signal(random_word());

    view! {
        <p class="qd-subtitle">"Mot à dessiner : " {word}</p>
        <button type="button" class="qd-btn" on:click=move |_| set_word.set(random_word())>
            "Autre mot"
        </button>
    }
}