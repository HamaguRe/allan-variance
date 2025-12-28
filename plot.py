# グラフ表示

import csv
import matplotlib.pyplot as plt
import numpy as np


tau = []  # 平均化時間[s]
adev = []  # アラン分散
mdev = []  # 修正アラン分散

# CSVからデータを読み出して配列に追加
with open('./result.csv') as f:
    reader = csv.reader(f)
    next(reader)  # ヘッダーは飛ばす
    for row in reader:
        nums = [float(v) for v in row]

        tau.append(nums[0])
        adev.append(nums[1])
        mdev.append(nums[2])

# 単位変更
coef = (180 / np.pi) * 3600  # [rad/s] -> [deg/h]
adev = np.array(adev) * coef
mdev = np.array(mdev) * coef

plt.figure(figsize=(8, 6))
plt.plot(tau, adev, marker='.', label='ADEV')
plt.plot(tau, mdev, marker='*', label='MDEV')

ax = plt.gca()
ax.spines['top'].set_color('none')
ax.set_xscale('log')  # x軸をlogスケールで描く
ax.set_yscale('log')
ax.legend()

plt.title('Allan Deviation') 
plt.xlabel('τ [s]',fontsize=18)
plt.ylabel('σ(τ) [deg/h]',fontsize=18)
plt.grid(which="both") # グリッド表示

plt.show()