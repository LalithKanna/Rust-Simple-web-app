
use stylist::style;
use yew::prelude::*;

#[function_component(Hero)]
fn hero() -> Html {
    let hero_style = style!(
        r#"
        text-align: center;
        margin-bottom: 3rem;

        img {
            border-radius: 50%;
            margin-bottom: 1rem;
        }

        h1 {
            font-size: 2.2rem;
            margin-bottom: 0.3rem;
        }

        p {
            margin: 0.2rem 0;
            line-height: 1.5;
        }
        "#
    )
    .unwrap();

    html! {
        <section class={hero_style}>
            <img
                src="assets/profile.png"
                alt="Photo of Lalith Kanna R"
                width="160"
            />
            <h1>{ "Lalith Kanna R" }</h1>
            <p>{ "Quantum Computing Developer Intern | Student Researcher" }</p>
            <p>{ "KwantumGResearchLabs, Bengaluru, India" }</p>
        </section>
    }
}
   


#[function_component(About)]
fn about() -> Html {
    let style = style!(
        r#"
        margin-bottom: 3rem;

        h2 {
            font-size: 1.5rem;
            margin-bottom: 0.5rem;
        }

        p {
            line-height: 1.7;
        }
        "#
    )
    .unwrap();

    html! {
        <section class={style}>
            <h2>{ "About Me" }</h2>
            <p>
                { "I am a curious student interested in science, quantum computing, artificial intelligence, and writing." }
            </p>
        </section>
    }
}



#[function_component(Projects)]
fn projects() -> Html {
    html! {
        <section>
            <h2>{ "Projects" }</h2>
            <ul>
                <li>
                    <a
                        href="https://github.com/LalithKanna/QcryptLab"
                        target="_blank"
                    >
                        { "Qcrypt Lab – Quantum Cryptography Tutorial Website" }
                    </a>
                </li>

                <li>
                    <a
                        href="https://github.com/LalithKanna/Variational-Quantum-Eigensolver-with-ZNE-Error-mitigation-and-Optuna-hyperparameter-Tuning"
                        target="_blank"
                    >
                        { "Variational Quantum Eigensolver with ZNE & Optuna" }
                    </a>
                </li>

                <li>
                    <a
                        href="https://github.com/LalithKanna/A.F.D.F.O."
                        target="_blank"
                    >
                        { "AI-Powered Fiber Deployment Feasibility Tool (A.D.F.O)" }
                    </a>
                </li>

                <li>
                    <a
                        href="https://github.com/LalithKanna/Complex-Valued-VAE"
                        target="_blank"
                    >
                        { "Complex-Valued VAE for Audio Reconstruction" }
                    </a>
                </li>

                <li>
                    <a
                        href="https://github.com/LalithKanna/Breast-Cancer-Tumor-Progression-Research-Portal"
                        target="_blank"
                    >
                        { "Breast Cancer Tumor Progression Prediction" }
                    </a>
                </li>

                <li>
                    <a
                        href="https://github.com/LalithKanna/Quantum_inspired_text_sampling_for_LLMs"
                        target="_blank"
                    >
                        { "Quantum-Inspired Text Sampling for LLMs" }
                    </a>
                </li>
            </ul>
        </section>
    }
}



#[function_component(Contact)]
fn contact() -> Html {
    html! {
        <section>
            <h2>{ "Contact" }</h2>
            <p>{ "Email: rlalithkanna@gmail.com" }</p>
            <li>
                    <a
                        href="https://github.com/LalithKanna"
                        target="_blank"
                    >
                        { "GitHub " }
                    </a>
                </li>
            <li>
                    <a href= "https://www.linkedin.com/in/lalith-kanna-ramakrishnan-69333a292" target="_blank">
                    {"LinkedIn"}
            </a>
                </li>
            <p>{"Phone no: +91 7094501353"}</p>
        </section>
    }
}

#[function_component(App)]
fn app() -> Html {
    let app_style = style!(
        r#"
        max-width: 900px;
        margin: 0 auto;
        padding: 2rem;
        font-family: system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
        "#
    )
    .unwrap();

    html! {
        <main class={app_style}>
            <Hero />
            <About />
            <Projects />
            <Contact />
        </main>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
