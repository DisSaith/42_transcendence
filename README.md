_This project has been created as part of the 42 curriculum by nofelten, ccauderl, jmetayer, opapouts and acohaut._

# FT\_TRANSCENDENCE

_nofelten, ccauderl, jmetayer, opapouts & acohaut_  
_(piscine of september's 2025 - 42 PARIS)_  


<ins>starting date</ins> : 13/11/2026  
<ins>last update</ins> : 30/11/2026  

## Mandatory
Ft_transcendence is a group project of 4-5 people to create a web application as our choice. We need to work together and organise teamwork to build the project following different specifications.

## Description  
.

Skills learning / improvement :
- .
- .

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
3) connect to https://localhost in any browser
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
