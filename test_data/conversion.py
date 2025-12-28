# スマホのIMUで取ったデータを扱いやすいフォーマットにまとめ直す

import csv

# CSVファイルを読んでヘッダと値を対応させた辞書型を返す
#
# --- CSV File ---
# TimeStep,x,y
# 0,0.01,-0.1
# 1,0.02,-0.2
# 2,0.03,-0.3
# ---- Return -----
# {'TimeStep': [0,1,2], 'x': [0.01,0.02,0.03], 'y': [-0.1,-0.2,-0.3]}
def load_csv(file_path):
    data_dict = {}
    with open(file_path, 'r', newline='', encoding='utf-8') as f:
        reader = csv.DictReader(f)
        for row in reader:
            for key, value in row.items():
                if key not in data_dict:
                    data_dict[key] = []
                data_dict[key].append(float(value))

    return data_dict


raw_data = load_csv('./raw_gyr1.csv')
f = open('./gyr1.csv', 'w')  # 上書きモード

#x = raw_data["Acceleration x (m/s^2)"]
#y = raw_data["Acceleration y (m/s^2)"]
#z = raw_data["Acceleration z (m/s^2)"]
x = raw_data["Gyroscope x (rad/s)"]
y = raw_data["Gyroscope y (rad/s)"]
z = raw_data["Gyroscope z (rad/s)"]

f.write('t[s],x,y,z\n')
t = 0
for i in range( len(x) ):
    line = '{:.4f},{:.7f},{:.7f},{:.7f}\n'.format(t, x[i] * 0.01, y[i] * 0.01, z[i] * 0.01)
    f.write(line)
    t += 0.0025
