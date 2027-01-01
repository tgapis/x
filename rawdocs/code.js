// Copy buttons on code blocks, and a zip download where a full Rust project is shown.
(function () {
  var table = Array.from({length: 256}, function (_, n) {
    for (var k = 0; k < 8; k++) n = n & 1 ? 0xEDB88320 ^ (n >>> 1) : n >>> 1;
    return n >>> 0;
  });
  function crc(b) {
    var c = ~0;
    for (var i = 0; i < b.length; i++) c = table[(c ^ b[i]) & 255] ^ (c >>> 8);
    return ~c >>> 0;
  }
  // Uncompressed zip, so no library is needed.
  function zip(files) {
    var enc = new TextEncoder(), out = [], dir = [], offset = 0, dirSize = 0;
    function rec(size, fields) {
      var v = new DataView(new ArrayBuffer(size));
      fields.forEach(function (f) { f[2] === 4 ? v.setUint32(f[0], f[1], true) : v.setUint16(f[0], f[1], true); });
      return new Uint8Array(v.buffer);
    }
    files.forEach(function (f) {
      var name = enc.encode(f[0]), data = enc.encode(f[1]), sum = crc(data), n = data.length;
      var local = rec(30, [[0,0x04034b50,4],[4,20],[12,33],[14,sum,4],[18,n,4],[22,n,4],[26,name.length]]);
      var entry = rec(46, [[0,0x02014b50,4],[4,20],[6,20],[14,33],[16,sum,4],[20,n,4],[24,n,4],[28,name.length],[42,offset,4]]);
      out.push(local, name, data);
      dir.push(entry, name);
      offset += 30 + name.length + n;
      dirSize += 46 + name.length;
    });
    var end = rec(22, [[0,0x06054b50,4],[8,files.length],[10,files.length],[12,dirSize,4],[16,offset,4]]);
    return new Blob(out.concat(dir, [end]), {type: "application/zip"});
  }
  if (typeof module !== "undefined") { module.exports = zip; return; }

  function button(text, onclick) {
    var b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.onclick = function () { onclick(b); };
    return b;
  }
  function copy(text, done) {
    function fallback() {
      var t = document.createElement("textarea");
      t.value = text;
      document.body.appendChild(t);
      t.select();
      var ok = document.execCommand("copy");
      t.remove();
      done(ok);
    }
    if (!navigator.clipboard) return fallback();
    navigator.clipboard.writeText(text).then(function () { done(true); }, fallback);
  }
  document.querySelectorAll("pre").forEach(function (pre) {
    if (pre.textContent.indexOf("---") === 0) return; // TL definitions
    var text = pre.textContent;
    pre.before(button("Copy", function (b) {
      copy(text, function (ok) {
        b.textContent = ok ? "Copied" : "Copy failed";
        setTimeout(function () { b.textContent = "Copy"; }, 1500);
      });
    }));
  });

  var cargo = document.querySelector('pre[data-file="Cargo.toml"]');
  var main = document.querySelector('pre[data-file="src/main.rs"]');
  if (!cargo || !main) return;
  var page = location.pathname.split("/").pop().replace(".html", "");
  var name = "ferogram-" + (page && page !== "index" ? page : "example").replace(/[^a-z0-9_-]/gi, "-");
  main.after(button("Download project (.zip)", function () {
    var a = document.createElement("a");
    a.href = URL.createObjectURL(zip([
      [name + "/Cargo.toml", '[package]\nname = "' + name + '"\nversion = "0.1.0"\nedition = "2021"\n\n' + cargo.textContent + "\n"],
      [name + "/src/main.rs", main.textContent + "\n"],
      [name + "/README.md", "# " + name + "\n\n" + (main.textContent.match(/^\/\/ (https\S+)/) || ["", ""])[1] + "\n\n## How to run\n\n1. Install Rust: https://rustup.rs.\n2. Put your API_ID and API_HASH from https://my.telegram.org in src/main.rs.\n3. Replace the placeholder values.\n4. In this folder, run `cargo run`.\n5. On the first run, enter your phone number or bot token.\n\n## Session security\n\nAnyone who has your session file has full access to the account, so treat it like a password.\n\n- Never share it or commit it. This project already ignores session files in .gitignore.\n- Restrict who can read it: `chmod 600 my.session`\n- If it leaks, end that session in Telegram under Settings > Devices.\n- Keep your API hash and bot token out of public code.\n\nYour use of the API must follow https://core.telegram.org/api/terms\n\n## More\n\n- Stable docs: https://docs.rs/ferogram\n- GitHub: https://github.com/ankit-chaubey/ferogram\n"],
      [name + "/.gitignore", "/target\n*.session\n*.session.db\n"]
    ]));
    a.download = name + ".zip";
    a.click();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }));
})();
