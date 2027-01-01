// What the polkit rules answer to what systemd asks. checks.nix puts the
// rules after this file and then calls decide(); `kill-switch.service` is in
// neverStop and the rest is as the module sets it.
var rules = [];
var polkit = {
  addRule: function (rule) {
    rules.push(rule);
  },
  Result: { YES: "yes", NO: "no", NOT_HANDLED: null },
};

var transient =
  "Authentication is required to start transient unit '$(unit)'.";

// The first answer, as polkit takes it.
function ask(user, details) {
  var action = {
    id: "org.freedesktop.systemd1.manage-units",
    lookup: function (name) {
      return details[name];
    },
  };
  for (var at = 0; at < rules.length; at++) {
    var answer = rules[at](action, { user: user });
    if (answer) {
      return answer;
    }
  }
  return null;
}

function expect(answer, user, details) {
  var got = ask(user, details);
  if (got !== answer) {
    throw new Error(user + " " + JSON.stringify(details) + ": " + got);
  }
}

function decide() {
  var daemon = "losos-system";
  var verbs = ["start", "stop", "restart", "reload"];
  for (var at = 0; at < verbs.length; at++) {
    var asked = { unit: "nginx.service", verb: verbs[at] };
    expect("yes", daemon, asked);
    expect(null, "alice", asked);
  }
  // systemd names no unit when it asks about a call for all of them.
  expect(null, daemon, {});
  expect(null, daemon, { unit: "nginx.service" });
  expect(null, daemon, {
    unit: "new.service",
    verb: "start",
    "polkit.message": transient,
  });
  expect("yes", daemon, {
    unit: "nginx.service",
    verb: "start",
    "polkit.message": "Authentication is required to start '$(unit)'.",
  });
  var others = ["kill", "clean", "set-property", "ref", "reset-failed"];
  for (at = 0; at < others.length; at++) {
    expect(null, daemon, { unit: "nginx.service", verb: others[at] });
  }
  expect(null, daemon, { unit: "debug-shell.service", verb: "start" });
  expect(null, daemon, { unit: "kill-switch.service", verb: "stop" });
  expect(null, daemon, { unit: "kill-switch.service", verb: "restart" });
  expect("yes", daemon, { unit: "kill-switch.service", verb: "reload" });
}
