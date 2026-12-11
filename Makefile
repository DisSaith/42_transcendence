RESET	:= \033[0m
BOLD   := \033[1m
RED    := \033[31m
GREEN  := \033[32m
YELLOW := \033[33m
BLUE   := \033[34m
CYAN   := \033[36m

all:
	@printf "\n$(BOLD)$(YELLOW)Launching dockers ...$(RESET)\n\n"
	docker compose up -d --build
	@printf "\n$(BOLD)$(GREEN)Ft_transcendence is ready !$(RESET)\n"
	@printf "$(BOLD)Connect you into any browser at $(CYAN)https://localhost\n\n$(RESET)"

down:
	@printf "\n$(BOLD)$(YELLOW)Stopping containers ...$(RESET)\n\n"
	docker compose down
	@printf "\n$(BOLD)$(GREEN)Every container is down!\n\n$(RESET)"

backend:
	@printf "\n$(BOLD)$(YELLOW)Make re backend container ...$(RESET)\n\n"
	docker compose up -d --build --no-deps backend
	@printf "\n$(BOLD)$(GREEN)The backend is ready !$(RESET)\n"
	@printf "$(BOLD)You can connect to any browser at $(CYAN)https://localhost\n\n$(RESET)"

frontend:
	@printf "\n$(BOLD)$(YELLOW)Make re frontend container ...$(RESET)\n\n"
	docker compose up -d --build --no-deps frontend
	@printf "\n$(BOLD)$(GREEN)The frontend is ready !$(RESET)\n"
	@printf "$(BOLD)You can connect to any browser at $(CYAN)https://localhost\n\n$(RESET)"

clean:
	@printf "\n$(BOLD)$(YELLOW)Stopping and deleting containers, network and volumes ...$(RESET)\\nn"
	docker compose down -v

fclean: clean
	@printf "\n$(BOLD)$(YELLOW)Full clean of containers ...$(RESET)\n"
	docker system prune -af
	@printf "\n$(BOLD)$(GREEN)Everything has been clean!\n\n$(RESET)"

re: fclean all

.PHONY: all down clean fclean re frontend backend
