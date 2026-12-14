use gloo_net::http::Request;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use leptos::{html, prelude::*};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, PointerEvent, ImageData};

#[component]
pub fn GamePage() -> impl IntoView {
    view! {
        <div class="qd-card-wide">
            <h1 class="qd-title">"Game"</h1>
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
        if !drawing.get_untracked() { return; }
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
                on:keypress=
            />
            <div class="qd-actions">
                <button type="button" class="qd-btn qd-btn-secondary" on:click=clear>
                    "Effacer"
                </button>
                <button type="button" class="qd-btn qd-btn-secondary" on:click=toggle_eraser>
                    {move || if erasing.get() { "Crayon" } else { "Gomme" }}
                </button>
            </div>
        </div>
    }
}