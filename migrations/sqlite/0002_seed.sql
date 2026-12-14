INSERT INTO section (id, name) VALUES
(1, 'Schwarzer Humor'),
(2, 'Flachwitze'),
(3, 'Alltag'),
(4, 'Absurdes'),
(5, 'Wortspiele');

INSERT INTO joke (id, section_id, text, rating, creation_date) VALUES
(1, 1, 'Warum tragen Menschen auf einer Beerdigung meistens schwarze Kleidung?' || char(13, 10) || 'Weil sie meistens keine gelbe anziehen.', 5, '2026-09-28'),

(2, 1, 'Was sagt ein Mann, nachdem er seinen eigenen Grabstein gesehen hat?' || char(13, 10) || 'Der steht schon ziemlich lange da.', 4, '2026-09-28'),

(3, 1, 'Warum ist ein Friedhof nachts besonders ruhig?' || char(13, 10) || 'Weil die meisten Menschen dort schlafen.', 5, '2026-09-28'),

(4, 1, 'Was macht ein Sarg, wenn es draußen regnet?' || char(13, 10) || 'Er bleibt ein Sarg.', 4, '2026-09-28'),

(5, 2, 'Wie nennt man einen Bumerang, der nicht zurückkommt?' || char(13, 10) || 'Einen Gegenstand, der nicht zurückkommt.', 5, '2026-09-28'),

(6, 2, 'Was ist grün und steht vor der Tür?' || char(13, 10) || 'Ein grüner Gegenstand vor der Tür.', 4, '2026-09-28'),

(7, 2, 'Warum hat der Mann eine Leiter gekauft?' || char(13, 10) || 'Weil er eine Leiter kaufen wollte.', 5, '2026-09-28'),

(8, 2, 'Was macht ein Keks unter einem Baum?' || char(13, 10) || 'Er liegt unter einem Baum.', 5, '2026-09-28'),

(9, 3, 'Warum schaut eine Person am Montagmorgen auf die Uhr?' || char(13, 10) || 'Um zu sehen, wie spät es ist.', 5, '2026-09-28'),

(10, 3, 'Was macht jemand, der im Supermarkt eine Banane kauft?' || char(13, 10) || 'Er kauft eine Banane.', 4, '2026-09-28'),

(11, 3, 'Warum öffnet ein Mensch morgens den Kühlschrank?' || char(13, 10) || 'Weil der Kühlschrank geschlossen ist.', 5, '2026-09-28'),

(12, 3, 'Was passiert, wenn man einen Regenschirm bei Regen öffnet?' || char(13, 10) || 'Der Regenschirm ist geöffnet.', 5, '2026-09-28'),

(13, 4, 'Warum steht ein Pinguin an einem Dienstag in einer Bäckerei?' || char(13, 10) || 'Weil er dort steht.', 5, '2026-09-28'),

(14, 4, 'Was macht ein Pferd, wenn es einen roten Luftballon sieht?' || char(13, 10) || 'Es sieht einen roten Luftballon.', 5, '2026-09-28'),

(15, 4, 'Warum sitzt ein Mann mit einem Regenschirm in seiner Küche?' || char(13, 10) || 'Weil er einen Regenschirm in seiner Küche hat.', 4, '2026-09-28'),

(16, 4, 'Was sagt ein Elefant, wenn er einen kleinen Löffel findet?' || char(13, 10) || 'Das ist ein kleiner Löffel.', 5, '2026-09-28'),

(17, 5, 'Wie nennt man einen Fisch, der gerne angelt?' || char(13, 10) || 'Einen Fisch, der gerne angelt.', 5, '2026-09-28'),

(18, 5, 'Was macht ein Schaf, wenn es keinen Pullover findet?' || char(13, 10) || 'Es hat keinen Pullover.', 4, '2026-09-28'),

(19, 5, 'Wie nennt man einen sehr kleinen Berg?' || char(13, 10) || 'Einen kleinen Berg.', 5, '2026-09-28'),

(20, 5, 'Was sagt eine Tomate, wenn sie eine andere Tomate sieht?' || char(13, 10) || 'Da ist eine andere Tomate.', 5, '2026-09-28');
