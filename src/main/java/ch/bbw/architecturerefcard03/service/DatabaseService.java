package ch.bbw.architecturerefcard03.service;

import ch.bbw.architecturerefcard03.model.Joke;
import ch.bbw.architecturerefcard03.model.Section;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.stereotype.Service;

import java.util.List;
import java.util.Optional;

@Service
public class DatabaseService {

    private final JokeRepository jokeRepository;
    private final SectionRepository sectionRepository;

    @Autowired
    public DatabaseService(
            JokeRepository jokeRepository,
            SectionRepository sectionRepository) {

        this.jokeRepository = jokeRepository;
        this.sectionRepository = sectionRepository;
    }

    public List<Joke> getJokes() {
        return jokeRepository.findAll();
    }

    public Optional<Joke> getJoke(long id) {
        return jokeRepository.findById(id);
    }

    public Joke createJoke(Joke joke) {
        if (joke.getSection() == null) {
            throw new IllegalArgumentException("Section is required");
        }

        long sectionId = joke.getSection().getId();

        Section section = sectionRepository.findById(sectionId)
                .orElseThrow(() ->
                        new IllegalArgumentException("Section not found: " + sectionId));

        joke.setSection(section);

        return jokeRepository.save(joke);
    }

    public Optional<Joke> updateJoke(long id, Joke joke) {
        return jokeRepository.findById(id)
                .map(existingJoke -> {
                    existingJoke.setText(joke.getText());
                    existingJoke.setRating(joke.getRating());
                    existingJoke.setCreationDate(joke.getCreationDate());

                    if (joke.getSection() != null) {
                        long sectionId = joke.getSection().getId();

                        Section section = sectionRepository.findById(sectionId)
                                .orElseThrow(() ->
                                        new IllegalArgumentException(
                                                "Section not found: " + sectionId));

                        existingJoke.setSection(section);
                    }

                    return jokeRepository.save(existingJoke);
                });
    }

    public boolean deleteJoke(long id) {
        if (!jokeRepository.existsById(id)) {
            return false;
        }

        jokeRepository.deleteById(id);
        return true;
    }
}
