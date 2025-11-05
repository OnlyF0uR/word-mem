%% Load data
load('HealEtal14.mat');  % loads 'data' structure

%% Load wordpool from text file
fid = fopen('ltpFR_wp.txt', 'r');
words = textscan(fid, '%s');  % read all words as strings
words = words{1};             % extract cell array
fclose(fid);
nWords = length(words);

%% Word count sanity check
max_index = max([data.pres_itemnos(:); data.rec_itemnos(:)]);
if max_index > nWords
    warning('Some word indices exceed the wordpool length.');
end

%% Initialize counters
present_count = zeros(nWords,1);  % times each word was presented
recalled_count = zeros(nWords,1); % times each word was recalled

%% Loop over trials
nTrials = length(data.subject);

for t = 1:nTrials
    study_items = data.pres_itemnos(t, 1:data.listLength);   % items presented
    recalled_items = data.rec_itemnos(t,:);                  % items recalled
    %recalled_items = recalled_items(recalled_items > 0);    % remove intrusions/repeats
    recalled_items = unique(recalled_items(recalled_items > 0));

    % Update present count for each study item
    for i = 1:length(study_items)
        present_count(study_items(i)) = present_count(study_items(i)) + 1;
    end

    % Update recalled count for each recalled item
    for i = 1:length(recalled_items)
        recalled_count(recalled_items(i)) = recalled_count(recalled_items(i)) + 1;
    end
end

%% Compute recall score per word
recall_score_per_word = recalled_count ./ present_count;
recall_score_per_word(isnan(recall_score_per_word)) = 0; % handle words never presented

%% Display results
fprintf('Word\tRecallScore\n');
for i = 1:nWords
    fprintf('%s\t%.3f\n', words{i}, recall_score_per_word(i));
end

% Print overal probablity across all words
mean_recall = mean(recall_score_per_word);
fprintf('Average recall probability across all words: %.3f\n', mean_recall);

%% Save to CSV
T = table(words, recall_score_per_word, 'VariableNames', {'Word', 'RecallScore'});
writetable(T, 'recall_scores_per_word.csv');
