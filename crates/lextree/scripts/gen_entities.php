<?php
// Asks PHP how html_entity_decode(ENT_QUOTES | ENT_HTML5) reads each named entity of the WHATWG list and each numeric entity.
$names = array_keys(json_decode(file_get_contents($argv[1]), true));
$named = [];
foreach ($names as $n) {
    $name = ltrim($n, '&');
    if (! str_ends_with($name, ';')) continue;
    if (! preg_match('/^[A-Za-z][A-Za-z0-9]{1,31};$/', $name)) continue;
    $d = html_entity_decode('&'.$name, ENT_QUOTES | ENT_HTML5, 'UTF-8');
    if ($d !== '&'.$name && $d !== '') $named[substr($name, 0, -1)] = $d;
}
ksort($named, SORT_STRING);
file_put_contents($argv[2], json_encode($named, JSON_UNESCAPED_UNICODE));
// Numeric: list the code points PHP leaves encoded, and any it maps to another character.
$kept = []; $mapped = [];
for ($cp = 0; $cp <= 0x10FFFF; $cp++) {
    $e = '&#'.$cp.';';
    $d = html_entity_decode($e, ENT_QUOTES | ENT_HTML5, 'UTF-8');
    if ($d === $e) { $kept[] = $cp; continue; }
    if (mb_ord($d, 'UTF-8') !== $cp || mb_strlen($d) !== 1) $mapped[$cp] = $d;
}
$ranges = [];
foreach ($kept as $cp) {
    $l = count($ranges) - 1;
    if ($l >= 0 && $ranges[$l][1] === $cp - 1) { $ranges[$l][1] = $cp; } else { $ranges[] = [$cp, $cp]; }
}
echo json_encode(['kept' => $ranges, 'mapped' => $mapped], JSON_UNESCAPED_UNICODE), "\n";
// Spot checks of the forms the pattern allows.
foreach (['&#x41;', '&#X41;', '&#0065;', '&#00000065;', '&#x0041;', '&#1114112;', '&amp', '&AMP;', '&Amp;'] as $e) {
    echo $e, ' => ', json_encode(html_entity_decode($e, ENT_QUOTES | ENT_HTML5, 'UTF-8')), "\n";
}
