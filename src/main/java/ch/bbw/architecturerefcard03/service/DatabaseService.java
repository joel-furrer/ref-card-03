package ch.bbw.architecturerefcard03.service;

import ch.bbw.architecturerefcard03.model.Joke;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.stereotype.Service;

import java.util.List;
import java.util.Optional;

@Service
public class DatabaseService {
	private final JokeRepository jokeRepository;

	@Autowired
	public DatabaseService(JokeRepository jokeRepository) {
		this.jokeRepository = jokeRepository;
	}

	public List<Joke> getJokes() {
		return jokeRepository.findAll();
	}

	public Optional<Joke> getJoke(long id) {
		return jokeRepository.findById(id);
	}

	public Joke createJoke(Joke joke) {
		return jokeRepository.save(joke);
	}

	public Optional<Joke> updateJoke(long id, Joke joke) {
		return jokeRepository.findById(id)
				.map(existingJoke -> {
					existingJoke.setText(joke.getText());
					existingJoke.setRating(joke.getRating());
					existingJoke.setCreationDate(joke.getCreationDate());
					existingJoke.setSection(joke.getSection());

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
