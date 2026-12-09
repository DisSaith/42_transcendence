RESET	:= \033[0m
BOLD   := \033[1m
RED    := \033[31m
GREEN  := \033[32m
YELLOW := \033[33m
BLUE   := \033[34m
CYAN   := \033[36m

all:
	@echo "\n$(BOLD)$(YELLOW)Launching dockers ...$(RESET)\n"
	docker compose up -d --build
	@echo "\n$(BOLD)$(GREEN)Ft_transcendence is ready !$(RESET)"
	@echo "$(BOLD)Connect you into any browser at $(CYAN)https://localhost\n$(RESET)"

down:
	@echo "\n$(BOLD)$(YELLOW)Stopping containers ...$(RESET)\n"
	docker compose down
	@echo "\n$(BOLD)$(GREEN)Every container is down!\n$(RESET)"

backend:
	@echo "\n$(BOLD)$(YELLOW)Make re backend container ...$(RESET)\n"
	docker compose up -d --build --no-deps backend
	@echo "\n$(BOLD)$(GREEN)The backend is ready !$(RESET)"
	@echo "$(BOLD)You can connect to any browser at $(CYAN)https://localhost\n$(RESET)"

frontend:
	@echo "\n$(BOLD)$(YELLOW)Make re frontend container ...$(RESET)\n"
	docker compose up -d --build --no-deps frontend
	@echo "\n$(BOLD)$(GREEN)The frontend is ready !$(RESET)"
	@echo "$(BOLD)You can connect to any browser at $(CYAN)https://localhost\n$(RESET)"

clean:
	@echo "\n$(BOLD)$(YELLOW)Stopping and deleting containers, network and volumes ...$(RESET)\n"
	docker compose down -v

fclean: clean
	@echo "\n$(BOLD)$(YELLOW)Full clean of containers ...$(RESET)\n"
	docker system prune -af
	@echo "\n$(BOLD)$(GREEN)Everything has been clean!\n$(RESET)"

re: fclean all

.PHONY: all down clean fclean re frontend backend
