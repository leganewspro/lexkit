<?php
// Writes src/clean/entities.rs: the named character references PHP's html_entity_decode reads with ENT_QUOTES | ENT_HTML5.
//
//   curl -sfL https://html.spec.whatwg.org/entities.json -o /tmp/entities.json
//   php scripts/gen_entities.php /tmp/entities.json > src/clean/entities.rs && cargo fmt
//
// Each name of the WHATWG list that ends with a semicolon is kept with the text this PHP decodes it to, so lextree
// decodes an entity exactly as the platform's cleanup did. The numeric rules are in character.rs (`decodes`).
declare(strict_types=1);

$named = [];
foreach (array_keys(json_decode(file_get_contents($argv[1]), true, 512, JSON_THROW_ON_ERROR)) as $entity) {
    if (preg_match('/^&([A-Za-z][A-Za-z0-9]{1,31});$/', $entity, $m) !== 1) {
        continue;
    }
    $decoded = html_entity_decode($entity, ENT_QUOTES | ENT_HTML5, 'UTF-8');
    if ($decoded !== $entity && $decoded !== '') {
        $named[$m[1]] = $decoded;
    }
}
ksort($named, SORT_STRING);

$rust = static function (string $text): string {
    $out = '';
    foreach (mb_str_split($text, 1, 'UTF-8') as $c) {
        $cp = mb_ord($c, 'UTF-8');
        $visible = $cp > 0x20 && $cp !== 0x7F && ! ($cp >= 0x80 && $cp <= 0xA0) && preg_match('/^[\p{L}\p{N}\p{P}\p{S}]$/u', $c) === 1;
        $out .= match (true) {
            $c === '"', $c === '\\' => '\\'.$c,
            $visible => $c,
            default => sprintf('\u{%x}', $cp),
        };
    }

    return $out;
};

echo "//! The named character references PHP's `html_entity_decode` reads with `ENT_QUOTES | ENT_HTML5`, generated.\n";
echo "//!\n";
echo "//! The names are those of the WHATWG list (<https://html.spec.whatwg.org/entities.json>) that end with a semicolon, each\n";
echo "//! kept with the text PHP decodes it to, so lextree decodes an entity exactly as the platform's cleanup did. Sorted\n";
echo "//! by name in byte order for a binary search. Regenerate it with `scripts/gen_entities.php`.\n\n";
echo "pub(super) static NAMED: &[(&str, &str)] = &[\n";
foreach ($named as $name => $text) {
    echo '    ("', $name, '", "', $rust($text), "\"),\n";
}
echo "];\n";
