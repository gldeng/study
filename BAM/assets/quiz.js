/* Reusable quiz component.
 * Markup:
 *   <div class="quiz" data-answer="2">
 *     <p class="q">Question?</p>
 *     <button>Option A</button> ... (order matters; data-answer is 0-based index)
 *     <p class="why">Explanation shown after answering.</p>
 *   </div>
 * Include once per page: <script src="../assets/quiz.js" defer></script>
 */
(function () {
  const css = `
  .quiz{border:1px solid var(--rule);border-radius:6px;padding:.9rem 1.1rem;margin:1.2rem 0}
  .quiz .q{margin:0 0 .6rem;font-weight:600}
  .quiz button{display:block;width:100%;text-align:left;margin:.3rem 0;padding:.45rem .7rem;font:inherit;font-size:.92rem;
    background:transparent;color:var(--ink);border:1px solid var(--rule);border-radius:4px;cursor:pointer}
  .quiz button:hover:not(:disabled){border-color:var(--accent)}
  .quiz button.right{border-color:var(--ok);color:var(--ok)}
  .quiz button.wrong{border-color:var(--bad);color:var(--bad);text-decoration:line-through}
  .quiz button:disabled{cursor:default}
  .quiz .why{display:none;font-size:.88rem;color:var(--muted);margin:.6rem 0 0}
  .quiz.done .why{display:block}
  .quiz-score{font-style:italic;color:var(--muted)}`;
  const style = document.createElement("style");
  style.textContent = css;
  document.head.appendChild(style);

  let answered = 0, correct = 0;
  const quizzes = document.querySelectorAll(".quiz");
  const score = document.querySelector(".quiz-score");

  quizzes.forEach((quiz) => {
    const answer = Number(quiz.dataset.answer);
    const buttons = [...quiz.querySelectorAll("button")];
    buttons.forEach((b, i) =>
      b.addEventListener("click", () => {
        buttons.forEach((x) => (x.disabled = true));
        buttons[answer].classList.add("right");
        if (i !== answer) b.classList.add("wrong");
        else correct++;
        answered++;
        quiz.classList.add("done");
        if (score) score.textContent = `${correct} / ${answered} correct` +
          (answered === quizzes.length ? (correct === answered ? ". Clean sweep." : ". Re-read the explanations for the ones you missed, then try again tomorrow.") : "");
      })
    );
  });
})();
