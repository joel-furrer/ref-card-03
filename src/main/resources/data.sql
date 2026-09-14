INSERT INTO `section` (`id`, `name`) VALUES
(1, 'Windows'),
(2, 'Java & Maven'),
(3, 'Ubuntu'),
(4, 'Docker'),
(5, 'Entwicklerleben');

INSERT INTO `joke` (`id`, `section_idfs`, `text`, `rating`, `creation_date`) VALUES
(1, 1, 'Warum braucht Windows so viele Updates?\r\nDamit es jedes Mal aufs Neue vergessen kann, was gestern funktioniert hat.', 5, '2026-09-14 10:00:00'),

(2, 1, 'Was macht ein Windows-PC, wenn alles funktioniert?\r\nEr installiert ein Update.', 5, '2026-09-14 10:01:00'),

(3, 1, 'Windows fragt: \"Möchten Sie Ihren Computer jetzt neu starten?\"\r\nDer Entwickler: \"Nein.\"\r\nWindows: \"Okay, ich mache es trotzdem.\"', 5, '2026-09-14 10:02:00'),

(4, 1, 'Warum hat Windows einen Papierkorb?\r\nDamit man dort die Hoffnung auf eine stabile Umgebung entsorgen kann.', 4, '2026-09-14 10:03:00'),

(5, 2, 'Warum trägt Java eine Brille?\r\nWeil es ständig nach seinen Objekten sucht.', 4, '2026-09-14 10:04:00'),

(6, 2, 'Was sagt Java zu C++?\r\n\"Du hast zu viele Pointer-Probleme.\"\r\nC++ antwortet: \"Dafür bin ich wenigstens schnell.\"\r\nJava: \"Geschwindigkeit ist überbewertet.\"', 5, '2026-09-14 10:05:00'),

(7, 2, 'Wie erkennt man einen Maven-Experten?\r\nEr sagt nicht \"Der Build ist kaputt\", sondern \"Ich lösche einfach den .m2-Ordner\".', 5, '2026-09-14 10:06:00'),

(8, 2, 'Maven: \"Ich brauche nur noch eine Dependency.\"\r\nAuch Maven: lädt 847 weitere Dependencies herunter.', 5, '2026-09-14 10:07:00'),

(9, 2, 'Warum dauert ein Maven-Build so lange?\r\nDamit der Entwickler genug Zeit hat, seine Lebensentscheidungen zu überdenken.', 5, '2026-09-14 10:08:00'),

(10, 3, 'Warum benutzt ein Ubuntu-Admin kein Wecker?\r\nWeil cron sowieso um 03:00 Uhr irgendein Problem findet.', 4, '2026-09-14 10:09:00'),

(11, 3, 'Ubuntu: \"Es gibt ein neues Update.\"\r\nEntwickler: \"Was wird dadurch besser?\"\r\nUbuntu: \"Das erfährst du beim nächsten Reboot.\"', 5, '2026-09-14 10:10:00'),

(12, 3, 'Warum ist Ubuntu so beliebt?\r\nWeil man dort für jedes Problem mindestens drei verschiedene Forenbeiträge findet, die sich gegenseitig widersprechen.', 5, '2026-09-14 10:11:00'),

(13, 3, 'Ubuntu sagt: \"Permission denied.\"\r\nDer Entwickler: \"Aber ich bin doch der Besitzer!\"\r\nUbuntu: \"Das ist süß.\"', 5, '2026-09-14 10:12:00'),

(14, 4, 'Warum benutzt jeder Docker?\r\nWeil \"Bei mir funktioniert es\" endlich auch auf dem Server funktionieren soll.', 5, '2026-09-14 10:13:00'),

(15, 4, 'Docker: \"Es ist nur ein kleiner Container.\"\r\nAuch Docker: 14 GB Images, 37 Volumes und 93 laufende Prozesse.', 5, '2026-09-14 10:14:00'),

(16, 4, 'Was macht ein Entwickler, wenn Docker nicht startet?\r\nEr startet Docker neu.\r\nWenn das nicht funktioniert, startet er den ganzen Server neu.\r\nWenn das auch nicht funktioniert, nennt er es ein Netzwerkproblem.', 5, '2026-09-14 10:15:00'),

(17, 5, 'Der Entwickler: \"Das dauert nur fünf Minuten.\"\r\nDie Realität: drei Stunden Debugging, zwei Kaffee und ein komplett neues Betriebssystem.', 5, '2026-09-14 10:16:00'),

(18, 5, 'Was ist der Unterschied zwischen einem Junior und einem Senior Developer?\r\nDer Junior weiß, wie man den Fehler behebt.\r\nDer Senior weiß, dass man besser nichts anfassen sollte.', 5, '2026-09-14 10:17:00'),

(19, 5, 'Programmierer: \"Ich habe den Fehler gefunden.\"\r\nKollege: \"Und?\"\r\nProgrammierer: \"Keine Ahnung, ich habe Angst, ihn anzufassen.\"', 5, '2026-09-14 10:18:00'),

(20, 5, 'Ein Entwickler löscht eine Zeile Code und plötzlich funktioniert alles.\r\nEr verbringt den Rest des Tages damit herauszufinden, warum.', 5, '2026-09-14 10:19:00');
