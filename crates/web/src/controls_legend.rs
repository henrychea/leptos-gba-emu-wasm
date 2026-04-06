use leptos::prelude::*;

#[component]
pub fn ControlsLegend() -> impl IntoView {
    view! {
        <div class="controls-legend">
            <h3>"Controls"</h3>
            <div class="controls-group">
                <h4>"D-Pad"</h4>
                <div class="control-row"><span class="key">"↑ ↓ ← →"</span><span class="action">"D-Pad"</span></div>
            </div>
            <div class="controls-group">
                <h4>"Buttons"</h4>
                <div class="control-row"><span class="key">"Z"</span><span class="action">"A"</span></div>
                <div class="control-row"><span class="key">"X"</span><span class="action">"B"</span></div>
            </div>
            <div class="controls-group">
                <h4>"Shoulders"</h4>
                <div class="control-row"><span class="key">"A"</span><span class="action">"L"</span></div>
                <div class="control-row"><span class="key">"S"</span><span class="action">"R"</span></div>
            </div>
            <div class="controls-group">
                <h4>"System"</h4>
                <div class="control-row"><span class="key">"Enter"</span><span class="action">"Start"</span></div>
                <div class="control-row"><span class="key">"Backspace"</span><span class="action">"Select"</span></div>
            </div>
        </div>
    }
}
