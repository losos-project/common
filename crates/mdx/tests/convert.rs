//! A Markdown note's text as MDX that says the same.

use losos_mdx::notes::Convert;

fn conv(s: &str) -> String {
    Convert::md_to_mdx(s).unwrap()
}

#[test]
fn braces_and_brackets_are_escaped_outside_code() {
    assert_eq!(
        conv("a {b} c < d `{x}` $\\{y\\}$ \\{z"),
        "a \\{b\\} c \\< d `{x}` $\\{y\\}$ \\{z"
    );
}

#[test]
fn html_comments_become_comments_and_html_text() {
    assert_eq!(
        conv("<!-- hidden -->\n\nx <br> y <kbd>K</kbd>"),
        "%% hidden %%\n\nx <br /> y <kbd>K</kbd>"
    );
    assert_eq!(
        conv("x <div>y</div> <u>open"),
        "x &lt;div>y&lt;/div> &lt;u>open"
    );
}

#[test]
fn autolinks_become_links() {
    assert_eq!(
        conv("see <https://x.y/a> and <a@b.cz>"),
        "see [https\\://x.y/a](https://x.y/a) and [a\\@b.cz](mailto:a@b.cz)"
    );
}

#[test]
fn indented_code_is_fenced() {
    assert_eq!(
        conv("text\n\n    let x = {1};\n    y"),
        "text\n\n```\nlet x = {1};\ny\n```"
    );
    assert_eq!(conv("> q\n>\n>     code"), "> q\n>\n> ```\n> code\n> ```");
}

#[test]
fn obsidian_syntax_is_kept() {
    let s = "---\ntags: [a]\n---\n# T\n[[x|y]] ![[p.png]] #tag ==h== %%c%% ^id\n\n> [!note] t\n> b\n\n- [ ] task\n\n```js\nconst a = {b: 1} < 2;\n```\n";
    assert_eq!(conv(s), s);
}

#[test]
fn autolink_literals_get_references() {
    assert_eq!(
        conv("see http://1.2.3.4:<p> x"),
        "see http://1.2.3.4:&lt;p> x"
    );
}

#[test]
fn front_matter_and_fences_stay() {
    let s = "---\na: \"{x}\"\n---\n```\n<div>{y}</div>\n```\n";
    assert_eq!(conv(s), s);
}
