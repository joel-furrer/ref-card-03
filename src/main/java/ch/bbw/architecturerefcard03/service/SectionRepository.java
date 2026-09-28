package ch.bbw.architecturerefcard03.service;

import ch.bbw.architecturerefcard03.model.Section;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.stereotype.Repository;

@Repository
public interface SectionRepository extends JpaRepository<Section, Long> {
}
