-- テストは DATABASE_URL の DB 名に番号を付けた DB を自動作成するため、その範囲だけ作成・操作を許可する
GRANT ALL PRIVILEGES ON `laravel\_%`.* TO 'laravel'@'%';
