package ch.bbw.architecturerefcard03.controller;

import ch.bbw.architecturerefcard03.model.Joke;
import ch.bbw.architecturerefcard03.service.DatabaseService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@CrossOrigin("http://localhost:3000")
@RequestMapping("/api/v1/jokes")
public class JokeRestController {
    private final DatabaseService databaseService;

    @Autowired
    public JokeRestController(DatabaseService databaseService) {
        this.databaseService = databaseService;
    }

    @GetMapping
    public List<Joke> getJokes() {
        return databaseService.getJokes();
    }

    @GetMapping("/{id}")
    public ResponseEntity<Joke> getJoke(@PathVariable long id) {
        return databaseService.getJoke(id)
                .map(ResponseEntity::ok)
                .orElse(ResponseEntity.notFound().build());
    }

    @PostMapping
    public ResponseEntity<Joke> createJoke(@RequestBody Joke joke) {
        Joke createdJoke = databaseService.createJoke(joke);
        return ResponseEntity.status(HttpStatus.CREATED).body(createdJoke);
    }

    @PutMapping("/{id}")
    public ResponseEntity<Joke> updateJoke(
            @PathVariable long id,
            @RequestBody Joke joke) {

        return databaseService.updateJoke(id, joke)
                .map(ResponseEntity::ok)
                .orElse(ResponseEntity.notFound().build());
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<Void> deleteJoke(@PathVariable long id) {
        if (databaseService.deleteJoke(id)) {
            return ResponseEntity.noContent().build();
        }

        return ResponseEntity.notFound().build();
    }
}
