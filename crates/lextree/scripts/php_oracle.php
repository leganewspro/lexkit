<?php
// Runs the platform's TextCleanupPipeline on JSON lines {id, text} from stdin and writes {id, text, counts, samples}.
declare(strict_types=1);
require (getenv('PLATFORM') ?: __DIR__.'/../../../../platform').'/api/vendor/autoload.php';
use Leganews\Corpus\Application\Service\TextCleanup\TextCleanupPipeline;
$p = new TextCleanupPipeline();
$t = 0.0;
while (($line = fgets(STDIN)) !== false) {
    $in = json_decode($line, true, 512, JSON_THROW_ON_ERROR);
    $s = microtime(true);
    $r = $p->clean($in['text']);
    $t += microtime(true) - $s;
    echo json_encode(['id' => $in['id'], 'text' => $r->text->value] + $r->report->toArray(), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
}
fwrite(STDERR, sprintf("php clean seconds: %.3f\n", $t));
