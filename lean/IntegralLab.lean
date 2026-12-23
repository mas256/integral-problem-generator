import Mathlib

/-! 生成した証明が使う補題。導関数は、ここの形のとおりに組み立てる。 -/

namespace IntegralLab

variable {u v : ℝ → ℝ} {u' v' x : ℝ}

theorem d_const (c : ℝ) : HasDerivAt (fun _ : ℝ => c) 0 x := hasDerivAt_const x c
theorem d_id : HasDerivAt (fun x : ℝ => x) 1 x := hasDerivAt_id' x
theorem d_add (hu : HasDerivAt u u' x) (hv : HasDerivAt v v' x) :
    HasDerivAt (fun x => u x + v x) (u' + v') x := hu.add hv
theorem d_mul (hu : HasDerivAt u u' x) (hv : HasDerivAt v v' x) :
    HasDerivAt (fun x => u x * v x) (u' * v x + u x * v') x := hu.mul hv
theorem d_pow (hu : HasDerivAt u u' x) (n : ℕ) (k : ℝ) (hk : k = n + 1) :
    HasDerivAt (fun x => u x ^ (n + 1)) (k * u x ^ n * u') x := by
  have h := hu.pow (n + 1)
  simp only [Nat.add_sub_cancel] at h
  convert h using 1
  rw [hk]; push_cast; ring
theorem d_inv (hu : HasDerivAt u u' x) (h : u x ≠ 0) :
    HasDerivAt (fun x => (u x)⁻¹) (-u' * (u x)⁻¹ ^ 2) x := by
  convert hu.inv h using 1
  rw [inv_pow, div_eq_mul_inv]
theorem d_sqrt (hu : HasDerivAt u u' x) (h : 0 < u x) :
    HasDerivAt (fun x => √(u x)) (u' * (√(u x))⁻¹ * (1 / 2)) x := by
  convert hu.sqrt h.ne' using 1
  simp only [div_eq_mul_inv, mul_inv]; ring
theorem d_log (hu : HasDerivAt u u' x) (h : u x ≠ 0) :
    HasDerivAt (fun x => Real.log (u x)) (u' * (u x)⁻¹) x := by
  convert hu.log h using 1
theorem d_logabs (hu : HasDerivAt u u' x) (h : u x ≠ 0) :
    HasDerivAt (fun x => Real.log |u x|) (u' * (u x)⁻¹) x := by
  simp only [Real.log_abs]; exact d_log hu h
theorem d_abs (hu : HasDerivAt u u' x) (h : u x ≠ 0) :
    HasDerivAt (fun x => |u x|) (|u x| * (u x)⁻¹ * u') x := by
  convert (hasDerivAt_abs h).comp x hu using 1
  congr 1
  rcases lt_or_gt_of_ne h with h' | h'
  · rw [abs_of_neg h', sign_neg h', neg_mul, mul_inv_cancel₀ h]; simp
  · rw [abs_of_pos h', sign_pos h', mul_inv_cancel₀ h]; simp
theorem d_exp (hu : HasDerivAt u u' x) :
    HasDerivAt (fun x => Real.exp (u x)) (Real.exp (u x) * u') x := hu.exp
theorem d_sin (hu : HasDerivAt u u' x) :
    HasDerivAt (fun x => Real.sin (u x)) (Real.cos (u x) * u') x := hu.sin
theorem d_cos (hu : HasDerivAt u u' x) :
    HasDerivAt (fun x => Real.cos (u x)) (-Real.sin (u x) * u') x := hu.cos
theorem d_tan (hu : HasDerivAt u u' x) (h : Real.cos (u x) ≠ 0) :
    HasDerivAt (fun x => Real.tan (u x)) ((Real.cos (u x))⁻¹ ^ 2 * u') x := by
  convert (Real.hasDerivAt_tan h).comp x hu using 1
  rw [inv_pow, one_div]
theorem d_arctan (hu : HasDerivAt u u' x) :
    HasDerivAt (fun x => Real.arctan (u x)) ((1 + u x ^ 2)⁻¹ * u') x := by
  convert hu.arctan using 1
  rw [one_div]
theorem d_rpow (a : ℝ) (ha : 0 < a) (hu : HasDerivAt u u' x) :
    HasDerivAt (fun x => a ^ (u x)) (a ^ (u x) * Real.log a * u') x := by
  convert (Real.hasStrictDerivAt_const_rpow ha (u x)).hasDerivAt.comp x hu using 1

theorem exp_mul_nat (b : ℝ) (n : ℕ) : Real.exp (n * b) = Real.exp b ^ n := Real.exp_nat_mul b n
theorem exp_neg_mul_nat (b : ℝ) (n : ℕ) : Real.exp (-(n * b)) = (Real.exp b)⁻¹ ^ n := by
  rw [Real.exp_neg, Real.exp_nat_mul, inv_pow]

theorem d_arcsin (hu : HasDerivAt u u' x) (h : 0 < 1 - u x ^ 2) :
    HasDerivAt (fun x => Real.arcsin (u x)) ((√(1 - u x ^ 2))⁻¹ * u') x := by
  have h1 : u x ≠ -1 := by rintro h'; rw [h'] at h; norm_num at h
  have h2 : u x ≠ 1 := by rintro h'; rw [h'] at h; norm_num at h
  convert (Real.hasDerivAt_arcsin h1 h2).comp x hu using 1
  rw [one_div]

/-! 定積分 -/

theorem d_arcsin' (hu : HasDerivAt u u' x) (h : 0 < 1 + (-1 : ℝ) * u x ^ 2) :
    HasDerivAt (fun x => Real.arcsin (u x)) ((√(1 + (-1 : ℝ) * u x ^ 2))⁻¹ * u') x := by
  have h' : 0 < 1 - u x ^ 2 := by linarith
  have e : 1 + (-1 : ℝ) * u x ^ 2 = 1 - u x ^ 2 := by ring
  rw [e]
  have a : u x ≠ -1 := by rintro a; rw [a] at h'; norm_num at h'
  have b : u x ≠ 1 := by rintro a; rw [a] at h'; norm_num at h'
  simpa [one_div] using (Real.hasDerivAt_arcsin a b).comp x hu

theorem sin_lt_cos {t : ℝ} (h1 : -(3 * Real.pi / 4) < t) (h2 : t < Real.pi / 4) :
    0 < Real.cos t - Real.sin t := by
  have h := Real.cos_pos_of_mem_Ioo (x := t + Real.pi / 4) ⟨by linarith, by linarith⟩
  rw [Real.cos_add, Real.cos_pi_div_four, Real.sin_pi_div_four] at h
  have p : (0 : ℝ) < √2 / 2 := by positivity
  exact (mul_pos_iff_of_pos_left p).1 (by linarith)
theorem cos_lt_sin {t : ℝ} (h1 : Real.pi / 4 < t) (h2 : t < 5 * Real.pi / 4) :
    0 < Real.sin t - Real.cos t := by
  have h := Real.cos_neg_of_pi_div_two_lt_of_lt (x := t + Real.pi / 4) (by linarith) (by linarith)
  rw [Real.cos_add, Real.cos_pi_div_four, Real.sin_pi_div_four] at h
  have p : (0 : ℝ) < √2 / 2 := by positivity
  exact (mul_pos_iff_of_pos_left p).1 (by linarith)
theorem sin_add_cos_pos {t : ℝ} (h1 : -(Real.pi / 4) < t) (h2 : t < 3 * Real.pi / 4) :
    0 < Real.sin t + Real.cos t := by
  have h := Real.sin_pos_of_pos_of_lt_pi (x := t + Real.pi / 4) (by linarith) (by linarith)
  rw [Real.sin_add, Real.cos_pi_div_four, Real.sin_pi_div_four] at h
  have p : (0 : ℝ) < √2 / 2 := by positivity
  exact (mul_pos_iff_of_pos_left p).1 (by linarith)
theorem sin_add_cos_neg {t : ℝ} (h1 : 3 * Real.pi / 4 < t) (h2 : t < 7 * Real.pi / 4) :
    Real.sin t + Real.cos t < 0 := by
  have h := sin_add_cos_pos (t := t - Real.pi) (by linarith) (by linarith)
  rw [Real.sin_sub_pi, Real.cos_sub_pi] at h
  linarith

/-- 閉区間で連続、開区間で導関数が被積分関数に等しい。 -/
theorem integral_eq {F f : ℝ → ℝ} {a b v : ℝ} (hab : a ≤ b)
    (hF : ContinuousOn F (Set.Icc a b)) (hd : ∀ x ∈ Set.Ioo a b, HasDerivAt F (f x) x)
    (hf : ContinuousOn f (Set.Icc a b)) (hv : F b - F a = v) : ∫ x in a..b, f x = v := by
  rw [← hv]
  refine intervalIntegral.integral_eq_sub_of_hasDerivAt_of_le hab hF hd ?_
  exact ContinuousOn.intervalIntegrable (by rwa [Set.uIcc_of_le hab])

theorem integral_eq_rev {F f : ℝ → ℝ} {a b v : ℝ} (hab : b ≤ a)
    (hF : ContinuousOn F (Set.Icc b a)) (hd : ∀ x ∈ Set.Ioo b a, HasDerivAt F (f x) x)
    (hf : ContinuousOn f (Set.Icc b a)) (hv : F b - F a = v) : ∫ x in a..b, f x = v := by
  rw [intervalIntegral.integral_symm, integral_eq hab hF hd hf rfl, ← hv]; ring

/-- 区間を分ける。 -/
theorem integral_split {f : ℝ → ℝ} {a b c v w : ℝ} (hab : a ≤ b) (hbc : b ≤ c)
    (hf : ContinuousOn f (Set.Icc a c)) (h1 : ∫ x in a..b, f x = v) (h2 : ∫ x in b..c, f x = w) :
    ∫ x in a..c, f x = v + w := by
  rw [← h1, ← h2, intervalIntegral.integral_add_adjacent_intervals]
  · exact ContinuousOn.intervalIntegrable
      (hf.mono (by rw [Set.uIcc_of_le hab]; exact Set.Icc_subset_Icc le_rfl hbc))
  · exact ContinuousOn.intervalIntegrable
      (hf.mono (by rw [Set.uIcc_of_le hbc]; exact Set.Icc_subset_Icc hab le_rfl))

/-- 対称性 `x ↦ c - x` を使う定積分（King property）。 -/
theorem king {f g : ℝ → ℝ} {a b c v : ℝ} (hab : a ≤ b) (hc : a + b = c)
    (hf : ContinuousOn f (Set.Icc a b)) (h : ∀ x ∈ Set.Icc a b, f x + f (c - x) = g x)
    (hg : ∫ x in a..b, g x = v) : ∫ x in a..b, f x = v / 2 := by
  have e : ∫ x in a..b, f (c - x) = ∫ x in a..b, f x := by
    rw [intervalIntegral.integral_comp_sub_left (fun x => f x) c, show c - b = a by linarith,
      show c - a = b by linarith]
  have i1 : IntervalIntegrable f MeasureTheory.volume a b :=
    ContinuousOn.intervalIntegrable (by rwa [Set.uIcc_of_le hab])
  have i2 : IntervalIntegrable (fun x => f (c - x)) MeasureTheory.volume a b := by
    refine ContinuousOn.intervalIntegrable ?_
    rw [Set.uIcc_of_le hab]
    exact hf.comp (by fun_prop) (fun x hx => ⟨by linarith [hx.2], by linarith [hx.1]⟩)
  have k : ∫ x in a..b, (f x + f (c - x)) = v := by
    rw [← hg]
    refine intervalIntegral.integral_congr (fun x hx => ?_)
    rw [Set.uIcc_of_le hab] at hx
    exact h x hx
  rw [intervalIntegral.integral_add i1 i2, e] at k
  linarith

/-- 逆関数の定積分。`g` は `f` の逆関数で、`x = f t` と置換する。 -/
theorem integral_inverse {f f' g : ℝ → ℝ} {p q α β v : ℝ} (hpq : p ≤ q)
    (hd : ∀ t ∈ Set.Icc p q, HasDerivAt f (f' t) t) (h0 : ∀ t ∈ Set.Icc p q, 0 ≤ f' t)
    (hg : ∀ t ∈ Set.Icc p q, g (f t) = t) (hα : f p = α) (hβ : f q = β)
    (hv : ∫ t in p..q, t * f' t = v) : ∫ x in α..β, g x = v := by
  have hcont : ContinuousOn f (Set.Icc p q) := fun t ht => (hd t ht).continuousAt.continuousWithinAt
  have hmono : MonotoneOn f (Set.Icc p q) := by
    refine monotoneOn_of_deriv_nonneg (convex_Icc p q) hcont ?_ ?_
    · intro t ht
      exact (hd t (interior_subset ht)).differentiableAt.differentiableWithinAt
    · intro t ht
      rw [(hd t (interior_subset ht)).deriv]
      exact h0 t (interior_subset ht)
  have himg : f '' Set.Icc p q = Set.Icc α β := by
    apply Set.Subset.antisymm
    · rintro _ ⟨t, ht, rfl⟩
      rw [← hα, ← hβ]
      exact ⟨hmono (Set.left_mem_Icc.2 hpq) ht ht.1, hmono ht (Set.right_mem_Icc.2 hpq) ht.2⟩
    · rw [← hα, ← hβ]; exact intermediate_value_Icc hpq hcont
  have hαβ : α ≤ β := by
    rw [← hα, ← hβ]; exact hmono (Set.left_mem_Icc.2 hpq) (Set.right_mem_Icc.2 hpq) hpq
  have hinj : Set.InjOn f (Set.Icc p q) := fun s hs t ht e => by rw [← hg s hs, ← hg t ht, e]
  rw [intervalIntegral.integral_of_le hαβ, ← MeasureTheory.integral_Icc_eq_integral_Ioc, ← himg,
    MeasureTheory.integral_image_eq_integral_abs_deriv_smul measurableSet_Icc
      (fun t ht => (hd t ht).hasDerivWithinAt) hinj, ← hv, intervalIntegral.integral_of_le hpq,
    ← MeasureTheory.integral_Icc_eq_integral_Ioc]
  refine MeasureTheory.setIntegral_congr_fun measurableSet_Icc (fun t ht => ?_)
  simp only [smul_eq_mul]
  rw [abs_of_nonneg (h0 t ht), hg t ht, mul_comm]

theorem sqrt_scale {t r q : ℝ} (hq : 0 ≤ q) (h : t = q ^ 2 * r) : √t = q * √r := by
  rw [h, Real.sqrt_mul (sq_nonneg q), Real.sqrt_sq hq]

theorem c_add {s : Set ℝ} (hu : ContinuousOn u s) (hv : ContinuousOn v s) :
    ContinuousOn (fun x => u x + v x) s := hu.add hv
theorem c_mul {s : Set ℝ} (hu : ContinuousOn u s) (hv : ContinuousOn v s) :
    ContinuousOn (fun x => u x * v x) s := hu.mul hv
theorem c_pow {s : Set ℝ} (hu : ContinuousOn u s) (n : ℕ) :
    ContinuousOn (fun x => u x ^ n) s := hu.pow n
theorem c_inv {s : Set ℝ} (hu : ContinuousOn u s) (h : ∀ x ∈ s, u x ≠ 0) :
    ContinuousOn (fun x => (u x)⁻¹) s := hu.inv₀ h
theorem c_sqrt {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => √(u x)) s := hu.sqrt
theorem c_abs {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => |u x|) s := hu.abs
theorem c_log {s : Set ℝ} (hu : ContinuousOn u s) (h : ∀ x ∈ s, u x ≠ 0) :
    ContinuousOn (fun x => Real.log (u x)) s := hu.log h
theorem c_logabs {s : Set ℝ} (hu : ContinuousOn u s) (h : ∀ x ∈ s, u x ≠ 0) :
    ContinuousOn (fun x => Real.log |u x|) s := by simp only [Real.log_abs]; exact hu.log h
theorem c_exp {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => Real.exp (u x)) s :=
  Real.continuous_exp.comp_continuousOn hu
theorem c_sin {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => Real.sin (u x)) s :=
  Real.continuous_sin.comp_continuousOn hu
theorem c_cos {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => Real.cos (u x)) s :=
  Real.continuous_cos.comp_continuousOn hu
theorem c_tan {s : Set ℝ} (hu : ContinuousOn u s) (h : ∀ x ∈ s, Real.cos (u x) ≠ 0) :
    ContinuousOn (fun x => Real.tan (u x)) s := by
  simp only [Real.tan_eq_sin_div_cos]; exact (c_sin hu).div (c_cos hu) h
theorem c_arctan {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => Real.arctan (u x)) s :=
  Real.continuous_arctan.comp_continuousOn hu
theorem c_arcsin {s : Set ℝ} (hu : ContinuousOn u s) : ContinuousOn (fun x => Real.arcsin (u x)) s :=
  Real.continuous_arcsin.comp_continuousOn hu
theorem c_rpow {s : Set ℝ} (a : ℝ) (ha : 0 < a) (hu : ContinuousOn u s) :
    ContinuousOn (fun x => a ^ (u x)) s :=
  (Real.continuous_const_rpow ha.ne').comp_continuousOn hu

/-! 端点での値 -/

theorem sqrt_val {t q r : ℝ} (hq : 0 ≤ q) (h : t = q ^ 2 * r) : √t = q * √r := by
  rw [h, Real.sqrt_mul (sq_nonneg q), Real.sqrt_sq hq]
theorem sqrt_sq_val {t q : ℝ} (hq : 0 ≤ q) (h : t = q ^ 2) : √t = q := by
  rw [h, Real.sqrt_sq hq]
theorem sqrt_mul_val {t a b : ℝ} (ha : 0 ≤ a) (h : t = a * b) : √t = √a * √b := by
  rw [h, Real.sqrt_mul ha]
/-- t² = q·wᵏ から log t を求める。 -/
theorem log_val {t q w v : ℝ} (n : ℕ) (hn : n ≠ 0) (ht : 0 < t) (hq : 0 < q) (hw : 0 < w)
    (k m : ℕ) (h : t ^ n * w ^ m = q * w ^ k) (hv : v = (Real.log q + (k - m) * Real.log w) / n) :
    Real.log t = v := by
  have e := congrArg Real.log h
  rw [Real.log_mul (pow_pos ht n).ne' (pow_pos hw m).ne', Real.log_mul hq.ne' (pow_pos hw k).ne',
    Real.log_pow, Real.log_pow, Real.log_pow] at e
  have hn' : (n : ℝ) ≠ 0 := Nat.cast_ne_zero.2 hn
  rw [hv, eq_div_iff hn']; linarith
theorem log_step {t p r : ℝ} (k : ℕ) (hp : 0 < p) (hr : 0 < r) (h : t = p ^ k * r) :
    Real.log t = k * Real.log p + Real.log r := by
  rw [h, Real.log_mul (pow_pos hp k).ne' hr.ne', Real.log_pow]
theorem log_div_val {t a b : ℝ} (ha : 0 < a) (hb : 0 < b) (h : t = a / b) :
    Real.log t = Real.log a - Real.log b := by rw [h, Real.log_div ha.ne' hb.ne']
theorem arctan_val {t θ s c : ℝ} (h1 : -(Real.pi / 2) < θ) (h2 : θ < Real.pi / 2)
    (hs : Real.sin θ = s) (hc : Real.cos θ = c) (hc0 : c ≠ 0) (h : t * c = s) : Real.arctan t = θ := by
  have : t = Real.tan θ := by rw [Real.tan_eq_sin_div_cos, hs, hc, eq_div_iff hc0, h]
  rw [this, Real.arctan_tan h1 h2]
theorem arcsin_val {t θ : ℝ} (h1 : -(Real.pi / 2) ≤ θ) (h2 : θ ≤ Real.pi / 2)
    (hs : Real.sin θ = t) : Real.arcsin t = θ := by rw [← hs, Real.arcsin_sin h1 h2]
theorem sin_pi_div_12 : Real.sin (Real.pi / 12) = √3 / 2 * (√2 / 2) - 1 / 2 * (√2 / 2) := by
  rw [show Real.pi / 12 = Real.pi / 3 - Real.pi / 4 by ring, Real.sin_sub]; simp
theorem cos_pi_div_12 : Real.cos (Real.pi / 12) = 1 / 2 * (√2 / 2) + √3 / 2 * (√2 / 2) := by
  rw [show Real.pi / 12 = Real.pi / 3 - Real.pi / 4 by ring, Real.cos_sub]; simp

theorem exp_log_val {t p : ℝ} (n : ℕ) (hp : 0 < p) (h : t = n * Real.log p) : Real.exp t = p ^ n := by
  rw [h, Real.exp_nat_mul, Real.exp_log hp]
theorem exp_log_neg {t p : ℝ} (n : ℕ) (hp : 0 < p) (h : t = -(n * Real.log p)) :
    Real.exp t = p⁻¹ ^ n := by rw [h, Real.exp_neg, Real.exp_nat_mul, Real.exp_log hp, inv_pow]
theorem exp_log_half {t p : ℝ} (hp : 0 < p) (h : t = 1 / 2 * Real.log p) : Real.exp t = √p := by
  have e : Real.exp t ^ 2 = p := by
    rw [← Real.exp_nat_mul, h, show ((2 : ℕ) : ℝ) * (1 / 2 * Real.log p) = Real.log p by push_cast; ring,
      Real.exp_log hp]
  rw [← e, Real.sqrt_sq (Real.exp_pos t).le]

theorem exp_log_halves {t p : ℝ} (n : ℕ) (hp : 0 < p) (h : t = n / 2 * Real.log p) :
    Real.exp t = √p ^ n := by
  rw [h, show (n / 2 * Real.log p : ℝ) = n * (1 / 2 * Real.log p) by ring, Real.exp_nat_mul,
    exp_log_half hp rfl]

theorem b2 : (1.414 : ℝ) < √2 ∧ √2 < 1.415 := by
  constructor <;> [rw [Real.lt_sqrt (by norm_num)]; rw [Real.sqrt_lt' (by norm_num)]] <;> norm_num
theorem b3 : (1.732 : ℝ) < √3 ∧ √3 < 1.733 := by
  constructor <;> [rw [Real.lt_sqrt (by norm_num)]; rw [Real.sqrt_lt' (by norm_num)]] <;> norm_num
theorem b5 : (2.236 : ℝ) < √5 ∧ √5 < 2.237 := by
  constructor <;> [rw [Real.lt_sqrt (by norm_num)]; rw [Real.sqrt_lt' (by norm_num)]] <;> norm_num

theorem b7 : (2.645 : ℝ) < √7 ∧ √7 < 2.646 := by
  constructor <;> [rw [Real.lt_sqrt (by norm_num)]; rw [Real.sqrt_lt' (by norm_num)]] <;> norm_num
theorem b13 : (3.605 : ℝ) < √13 ∧ √13 < 3.606 := by
  constructor <;> [rw [Real.lt_sqrt (by norm_num)]; rw [Real.sqrt_lt' (by norm_num)]] <;> norm_num
theorem b6 : (2.448 : ℝ) < √2 * √3 ∧ √2 * √3 < 2.453 := by
  constructor <;> nlinarith [b2.1, b2.2, b3.1, b3.2]
theorem b10 : (3.161 : ℝ) < √2 * √5 ∧ √2 * √5 < 3.166 := by
  constructor <;> nlinarith [b2.1, b2.2, b5.1, b5.2]
theorem b42 : (6.47 : ℝ) < √2 * √3 * √7 ∧ √2 * √3 * √7 < 6.5 := by
  constructor <;> nlinarith [b6.1, b6.2, b7.1, b7.2]

/-- 定数の大小。π、√2、√3、√5、e、log 2 の評価を使う。 -/
macro "cnum" : tactic => `(tactic| first
  | positivity
  | (norm_num; done)
  | linarith [Real.pi_gt_d2, Real.pi_lt_d2, b2.1, b2.2, b3.1, b3.2, b5.1, b5.2, b6.1, b6.2, b7.1,
      b7.2, b10.1, b10.2, b13.1, b13.2, b42.1, b42.2]
  | linarith [Real.pi_gt_d2, Real.pi_lt_d2, b2.1, b2.2, b3.1, b3.2, b5.1, b5.2, Real.exp_one_gt_d9,
      Real.exp_one_lt_d9, Real.log_two_gt_d9, Real.log_two_lt_d9]
  | nlinarith [Real.pi_gt_d2, Real.pi_lt_d2, b2.1, b2.2, b3.1, b3.2, b5.1, b5.2, Real.exp_one_gt_d9,
      Real.exp_one_lt_d9, Real.log_two_gt_d9, Real.log_two_lt_d9])

/-! 置換で両端が入れ替わる場合 -/

theorem king_map {f g φ ψ : ℝ → ℝ} {a b v : ℝ} (hab : a ≤ b) (ha : φ a = b) (hb : φ b = a)
    (hm : ∀ x ∈ Set.Icc a b, φ x ∈ Set.Icc a b)
    (hd : ∀ x ∈ Set.Icc a b, HasDerivAt φ (-(ψ x)) x) (hψ : ContinuousOn ψ (Set.Icc a b))
    (hf : ContinuousOn f (Set.Icc a b)) (h : ∀ x ∈ Set.Icc a b, f x + f (φ x) * ψ x = g x)
    (hg : ∫ x in a..b, g x = v) : ∫ x in a..b, f x = v / 2 := by
  have hφ : ContinuousOn φ (Set.Icc a b) := fun x hx => (hd x hx).continuousAt.continuousWithinAt
  have e : ∫ x in a..b, f (φ x) * ψ x = ∫ x in a..b, f x := by
    have k := intervalIntegral.integral_comp_mul_deriv'' (a := a) (b := b) (f := φ)
      (f' := fun x => -(ψ x)) (g := f) (by rwa [Set.uIcc_of_le hab])
      (fun x hx => by
        rw [min_eq_left hab, max_eq_right hab] at hx
        exact (hd x (Set.Ioo_subset_Icc_self hx)).hasDerivWithinAt)
      (by rw [Set.uIcc_of_le hab]; exact hψ.neg)
      (hf.mono (by rw [Set.uIcc_of_le hab]; rintro _ ⟨x, hx, rfl⟩; exact hm x hx))
    rw [ha, hb, intervalIntegral.integral_symm a b] at k
    have r : (fun x => (f ∘ φ) x * -(ψ x)) = fun x => -(f (φ x) * ψ x) := by
      funext x; simp [Function.comp]
    rw [r, intervalIntegral.integral_neg] at k
    linarith
  have i1 : IntervalIntegrable f MeasureTheory.volume a b :=
    ContinuousOn.intervalIntegrable (by rwa [Set.uIcc_of_le hab])
  have i2 : IntervalIntegrable (fun x => f (φ x) * ψ x) MeasureTheory.volume a b := by
    refine ContinuousOn.intervalIntegrable ?_
    rw [Set.uIcc_of_le hab]
    exact (hf.comp hφ hm).mul hψ
  have k : ∫ x in a..b, (f x + f (φ x) * ψ x) = v := by
    rw [← hg]
    refine intervalIntegral.integral_congr (fun x hx => ?_)
    rw [Set.uIcc_of_le hab] at hx
    exact h x hx
  rw [intervalIntegral.integral_add i1 i2, e] at k
  linarith

/-- `x ↦ 1/x` で両端が入れ替わる場合。 -/
theorem king_inv {f g : ℝ → ℝ} {a b v : ℝ} (hab : a ≤ b) (h0 : 0 < a) (hc : a * b = 1)
    (hf : ContinuousOn f (Set.Icc a b))
    (h : ∀ x ∈ Set.Icc a b, f x + f x⁻¹ * x⁻¹ ^ 2 = g x)
    (hg : ∫ x in a..b, g x = v) : ∫ x in a..b, f x = v / 2 := by
  have p : ∀ x ∈ Set.Icc a b, 0 < x := fun x hx => lt_of_lt_of_le h0 hx.1
  have hb : 0 < b := lt_of_lt_of_le h0 hab
  have ea : a⁻¹ = b := inv_eq_of_mul_eq_one_right hc
  have eb : b⁻¹ = a := inv_eq_of_mul_eq_one_left hc
  refine king_map (φ := fun x => x⁻¹) (ψ := fun x => x⁻¹ ^ 2) hab ea eb ?_ ?_ ?_ hf h hg
  · intro x hx
    exact ⟨eb ▸ inv_anti₀ (p x hx) hx.2, ea ▸ inv_anti₀ h0 hx.1⟩
  · intro x hx
    simpa [inv_pow] using hasDerivAt_inv (p x hx).ne'
  · exact (continuousOn_inv₀.mono (fun x hx => (p x hx).ne')).pow 2

/-- `x ↦ c(c-x)/(c+x)` で `0` と `c` が入れ替わる場合（`x = c tan θ` の対称性）。 -/
theorem king_mobius {f g : ℝ → ℝ} {c v : ℝ} (hc : 0 < c) (hf : ContinuousOn f (Set.Icc 0 c))
    (h : ∀ x ∈ Set.Icc 0 c, f x + f (c * (c + (-1) * x) * (c + x)⁻¹) * (2 * c ^ 2 * (c + x)⁻¹ ^ 2) = g x)
    (hg : ∫ x in (0:ℝ)..c, g x = v) : ∫ x in (0:ℝ)..c, f x = v / 2 := by
  have p : ∀ x ∈ Set.Icc 0 c, 0 < c + x := fun x hx => by linarith [hx.1]
  refine king_map (φ := fun x => c * (c + (-1) * x) * (c + x)⁻¹) (ψ := fun x => 2 * c ^ 2 * (c + x)⁻¹ ^ 2)
    hc.le (by field_simp) (by simp) ?_ ?_ ?_ hf h hg
  · intro x hx
    have q := p x hx
    constructor
    · exact mul_nonneg (mul_nonneg hc.le (by linarith [hx.2])) (inv_pos.2 q).le
    · show c * (c + (-1) * x) * (c + x)⁻¹ ≤ c
      rw [← div_eq_mul_inv, div_le_iff₀ q]; nlinarith [hx.1, hx.2]
  · intro x hx
    have q := (p x hx).ne'
    have d := (((((hasDerivAt_id' x).const_mul (-1)).const_add c)).const_mul c).mul (((hasDerivAt_id' x).const_add c).inv q)
    refine d.congr_deriv ?_
    field_simp
    ring
  · exact continuousOn_const.mul (((continuousOn_const.add continuousOn_id).inv₀
      (fun x hx => (p x hx).ne')).pow 2)

theorem arctan_half {t u θ : ℝ} (h1 : -1 < t) (h2 : t < 1) (hu : u * (1 - t ^ 2) = 2 * t)
    (h : Real.arctan u = 2 * θ) : Real.arctan t = θ := by
  have q : 1 - t ^ 2 ≠ 0 := by nlinarith
  have e := Real.two_mul_arctan h1 h2
  rw [← (eq_div_iff q).2 hu, h] at e
  linarith
theorem arctan_compl {t s θ : ℝ} (h0 : 0 < t) (hs : t * s = 1) (h : Real.arctan s = θ) :
    Real.arctan t = Real.pi / 2 - θ := by
  have e := Real.arctan_inv_of_pos h0
  rw [inv_eq_of_mul_eq_one_right hs, h] at e
  linarith

theorem sin_pos_int (k : ℤ) {t : ℝ} (h1 : k * (2 * Real.pi) < t) (h2 : t < k * (2 * Real.pi) + Real.pi) :
    0 < Real.sin t := by
  rw [← Real.sin_sub_int_mul_two_pi t k]
  exact Real.sin_pos_of_pos_of_lt_pi (by linarith) (by linarith)
theorem sin_neg_int (k : ℤ) {t : ℝ} (h1 : k * (2 * Real.pi) - Real.pi < t) (h2 : t < k * (2 * Real.pi)) :
    Real.sin t < 0 := by
  rw [← Real.sin_sub_int_mul_two_pi t k]
  exact Real.sin_neg_of_neg_of_neg_pi_lt (by linarith) (by linarith)
theorem cos_pos_int (k : ℤ) {t : ℝ} (h1 : k * (2 * Real.pi) - Real.pi / 2 < t)
    (h2 : t < k * (2 * Real.pi) + Real.pi / 2) : 0 < Real.cos t := by
  rw [← Real.cos_sub_int_mul_two_pi t k]
  exact Real.cos_pos_of_mem_Ioo ⟨by linarith, by linarith⟩
theorem cos_neg_int (k : ℤ) {t : ℝ} (h1 : k * (2 * Real.pi) + Real.pi / 2 < t)
    (h2 : t < k * (2 * Real.pi) + 3 * Real.pi / 2) : Real.cos t < 0 := by
  rw [← Real.cos_sub_int_mul_two_pi t k]
  exact Real.cos_neg_of_pi_div_two_lt_of_lt (by linarith) (by linarith)

end IntegralLab
