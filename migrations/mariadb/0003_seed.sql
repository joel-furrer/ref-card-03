INSERT INTO section (id, name) VALUES
(1, 'Schwarzer Humor'),
(2, 'Flachwitze'),
(3, 'Alltag'),
(4, 'Absurdes'),
(5, 'Wortspiele');

INSERT INTO joke (id, section_id, text, rating, creation_date) VALUES
(1, 1, CONCAT('Warum tragen Menschen auf einer Beerdigung meistens schwarze Kleidung?', CHAR(13, 10), 'Weil sie meistens keine gelbe anziehen.'), 5, '2026-09-28'),

(2, 1, CONCAT('Was sagt ein Mann, nachdem er seinen eigenen Grabstein gesehen hat?', CHAR(13, 10), 'Der steht schon ziemlich lange da.'), 4, '2026-09-28'),

(3, 1, CONCAT('Warum ist ein Friedhof nachts besonders ruhig?', CHAR(13, 10), 'Weil die meisten Menschen dort schlafen.'), 5, '2026-09-28'),

(4, 1, CONCAT('Was macht ein Sarg, wenn es draußen regnet?', CHAR(13, 10), 'Er bleibt ein Sarg.'), 4, '2026-09-28'),

(5, 2, CONCAT('Wie nennt man einen Bumerang, der nicht zurückkommt?', CHAR(13, 10), 'Einen Gegenstand, der nicht zurückkommt.'), 5, '2026-09-28'),

(6, 2, CONCAT('Was ist grün und steht vor der Tür?', CHAR(13, 10), 'Ein grüner Gegenstand vor der Tür.'), 4, '2026-09-28'),

(7, 2, CONCAT('Warum hat der Mann eine Leiter gekauft?', CHAR(13, 10), 'Weil er eine Leiter kaufen wollte.'), 5, '2026-09-28'),

(8, 2, CONCAT('Was macht ein Keks unter einem Baum?', CHAR(13, 10), 'Er liegt unter einem Baum.'), 5, '2026-09-28'),

(9, 3, CONCAT('Warum schaut eine Person am Montagmorgen auf die Uhr?', CHAR(13, 10), 'Um zu sehen, wie spät es ist.'), 5, '2026-09-28'),

(10, 3, CONCAT('Was macht jemand, der im Supermarkt eine Banane kauft?', CHAR(13, 10), 'Er kauft eine Banane.'), 4, '2026-09-28'),

(11, 3, CONCAT('Warum öffnet ein Mensch morgens den Kühlschrank?', CHAR(13, 10), 'Weil der Kühlschrank geschlossen ist.'), 5, '2026-09-28'),

(12, 3, CONCAT('Was passiert, wenn man einen Regenschirm bei Regen öffnet?', CHAR(13, 10), 'Der Regenschirm ist geöffnet.'), 5, '2026-09-28'),

(13, 4, CONCAT('Warum steht ein Pinguin an einem Dienstag in einer Bäckerei?', CHAR(13, 10), 'Weil er dort steht.'), 5, '2026-09-28'),

(14, 4, CONCAT('Was macht ein Pferd, wenn es einen roten Luftballon sieht?', CHAR(13, 10), 'Es sieht einen roten Luftballon.'), 5, '2026-09-28'),

(15, 4, CONCAT('Warum sitzt ein Mann mit einem Regenschirm in seiner Küche?', CHAR(13, 10), 'Weil er einen Regenschirm in seiner Küche hat.'), 4, '2026-09-28'),

(16, 4, CONCAT('Was sagt ein Elefant, wenn er einen kleinen Löffel findet?', CHAR(13, 10), 'Das ist ein kleiner Löffel.'), 5, '2026-09-28'),

(17, 5, CONCAT('Wie nennt man einen Fisch, der gerne angelt?', CHAR(13, 10), 'Einen Fisch, der gerne angelt.'), 5, '2026-09-28'),

(18, 5, CONCAT('Was macht ein Schaf, wenn es keinen Pullover findet?', CHAR(13, 10), 'Es hat keinen Pullover.'), 4, '2026-09-28'),

(19, 5, CONCAT('Wie nennt man einen sehr kleinen Berg?', CHAR(13, 10), 'Einen kleinen Berg.'), 5, '2026-09-28'),

(20, 5, CONCAT('Was sagt eine Tomate, wenn sie eine andere Tomate sieht?', CHAR(13, 10), 'Da ist eine andere Tomate.'), 5, '2026-09-28');
