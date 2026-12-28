_This project has been created as part of the 42 curriculum by nofelten, ccauderl, jmetayer, opapouts and acohaut._

# FT\_TRANSCENDENCE

_nofelten, ccauderl, jmetayer, opapouts & acohaut_  
_(piscine of september's 2025 - 42 PARIS)_  


<ins>starting date</ins> : 13/11/2026  
<ins>last update</ins> : 14/12/2026  

## Mandatory
Ft_transcendence is a group project (4 to 5 members) about creating a web application of our choice. We need to define our project idea, establish clear roles and organise our teamwork to build the project following different specifications.

## Description  
   The project we chose is called **Dessin Rapide**. It is based on the [Quick, Draw!](https://quickdraw.withgoogle.com/) online browser game developed by the Google Creative Lab and Data Arts Team and published by Google LLC. The goal is to make an AI model guess a word by drawing a picture. The dataset used to train their model is open-source so we chose to base our project on it.

### Modules
For this project, we chose to do these modules from the subject :
- Web
    - Major: Use a framework for both the frontend and backend.
    - Major: Implement real-time features using WebSockets or similar technology.
- User Management
    - Major: Standard user management and authentication.
    - Minor: Game statistics and match history.
    - Minor: User activity analytics and insights dashboard.
- Artificial Intelligence
    - Minor: Image recognition and tagging system.
- Cybersecurity
    - Major: Implement WAF/ModSecurity (hardened) and HashiCorp Vault for secrets.
- Gaming and user experience
    - Major: Implement a complete web-based game where users can play against each other.
    - Major: Remote players — Enable two players on separate computers to play the same game in real-time.
    - Major: Multiplayer game (more than two players).
    - Minor: A gamification system to reward users for their actions.
    - Minor: Implement spectator mode for games.

## Instructions  
***Usage***  
1) launch dockers
```bash
   docker compose up -d --build
``` 
2) check dockers  
```bash
   docker ps
``` 
3) connect to https://localhost:8443 in any browser
4) register your account
5) try our game

***Verifications***
1) turn down dockers
```bash
   docker compose down
```
2) verify our database has well stocked users' registrations
```bash
docker exec -it postgresql psql -U admin -d dessin_rapide -c "SELECT id, username, email FROM users;"
```
3) rerun dockers and log in to our web application

## Ressources
<ins>Convolutionnal Neural Network</ins> (Fidle tutorial from the CNRS) :
https://youtube.com/playlist?list=PLlI0-qAzf2SY1RLVeGykYTbTp42rVtJF7&si=LU0T-thwLDAuMtOb   
<ins>Rust documentation</ins> : https://doc.rust-lang.org/stable/book/index.html   
<ins>Web application full-stack Rust</ins> (Youtube tutorial) : https://www.youtube.com/watch?v=iPNEhKMIqNg&t=4s    
<ins>HTML elements</ins> : https://www.ionos.fr/digitalguide/sites-internet/developpement-web/balises-htlm/     
<ins>SQLX tutorial</ins> (to connect backend to postgresql) : https://clickhouse.com/docs/products/managed-postgres/guides/rust   
<ins>WebSocket handled by Axum</ins> (backend framework) : https://medium.com/@itsuki.enjoy/rust-websocket-with-axum-for-realtime-communications-49a93468268f   
