CREATE TABLE joke (
    id BIGINT PRIMARY KEY AUTO_INCREMENT,
    section_id BIGINT NOT NULL,
    text TEXT NOT NULL CHECK (text REGEXP '[^[:space:]]' AND LOCATE(CHAR(0), text) = 0),
    rating INT NOT NULL CHECK (rating BETWEEN 0 AND 10),
    creation_date DATE NOT NULL CHECK (
        YEAR(creation_date) > 0 AND MONTH(creation_date) > 0 AND DAY(creation_date) > 0
    ),
    INDEX joke_section (section_id),
    FOREIGN KEY (section_id) REFERENCES section(id) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin;
